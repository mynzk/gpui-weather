//! 笔记日历的领域模型：标记符号、每日笔记，以及日期计算函数。
//! 不依赖 gpui。由于数据保存在本地，领域结构体同时也是文件格式
//! （保留 `version` 字段，便于将来格式变化时做迁移）。

use std::collections::BTreeMap;

use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};

// ───────────────────────── 数据 ─────────────────────────

/// 可以画在日期上的标记符号。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    /// 画圈
    Circle,
    /// 下划线
    Underline,
    /// 高亮
    Highlight,
    /// 星标
    Star,
}

/// 某一天的记录：标记 + 笔记。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DayEntry {
    #[serde(default)]
    pub mark: Option<Mark>,

    #[serde(default)]
    pub note: String,
}

impl DayEntry {
    /// 既没有标记也没有笔记，即视为空记录。
    pub fn is_empty(&self) -> bool {
        self.mark.is_none() && self.note.is_empty()
    }
}

/// 当前的数据文件格式版本。
pub const FORMAT_VERSION: u32 = 1;

/// 供 serde 使用：旧文件缺少 `version` 字段时的默认值。
fn default_version() -> u32 {
    FORMAT_VERSION
}

/// 用户的全部数据。键为 "YYYY-MM-DD"（按时间排序，且便于直接阅读）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalendarData {
    #[serde(default = "default_version")]
    pub version: u32,

    #[serde(default)]
    pub days: BTreeMap<String, DayEntry>,
}

impl Default for CalendarData {
    fn default() -> Self {
        Self {
            version: FORMAT_VERSION,
            days: BTreeMap::new(),
        }
    }
}

/// 把日期转换为 `days` 使用的键，如 `2026-01-05`。
pub fn day_key(date: Date) -> String {
    date.strftime("%Y-%m-%d").to_string()
}

impl CalendarData {
    /// 读取某天的记录；没有记录时返回空记录。
    pub fn entry(&self, date: Date) -> DayEntry {
        self.days.get(&day_key(date)).cloned().unwrap_or_default()
    }

    /// `date` 所在月份的全部记录，按日期排序。
    pub fn month_entries(&self, date: Date) -> Vec<(Date, DayEntry)> {
        let (first, last) = (date.first_of_month(), date.last_of_month());
        self.days
            .range(day_key(first)..=day_key(last))
            .filter_map(|(key, entry)| Some((key.parse().ok()?, entry.clone())))
            .collect()
    }

    /// 设置或清除标记；清除标记时会同时清空笔记。
    /// 返回 `true` 表示数据确实发生了变化（用来判断是否需要写文件）。
    pub fn set_mark(&mut self, date: Date, mark: Option<Mark>) -> bool {
        self.update(date, |e| {
            e.mark = mark;
            if mark.is_none() {
                e.note.clear();
            }
        })
    }

    /// 同时设置标记和笔记（笔记会去掉末尾空白）；有笔记但没有标记时拒绝修改并返回 `false`。
    /// 返回值含义同 `set_mark`。
    pub fn set_entry(&mut self, date: Date, mark: Option<Mark>, note: &str) -> bool {
        let note = note.trim_end().to_string();
        if !note.is_empty() && mark.is_none() {
            return false;
        }
        self.update(date, |e| {
            e.mark = mark;
            e.note = note;
        })
    }

    /// 整理数据：清空没有标记的笔记，并删除空记录。
    pub fn normalize(&mut self) {
        self.days.retain(|_, entry| {
            if entry.mark.is_none() {
                entry.note.clear();
            }
            !entry.is_empty()
        });
    }

    /// `set_*` 的修改都经过这里：比较修改前后的内容，并彻底删除空记录，让文件保持精简。
    fn update(&mut self, date: Date, f: impl FnOnce(&mut DayEntry)) -> bool {
        let key = day_key(date);

        let before = self.days.get(&key).cloned().unwrap_or_default();

        let mut after = before.clone();

        f(&mut after);

        // 内容没有变化，告诉调用方无需写文件
        if after == before {
            return false;
        }

        if after.is_empty() {
            self.days.remove(&key);
        } else {
            self.days.insert(key, after);
        }

        true
    }
}

// ───────────────────────── 日期 ─────────────────────────

/// 系统时区的今天。
pub fn today() -> Date {
    Timestamp::now()
        .to_zoned_datetime(TimeZone::system())
        .date()
}

/// 平移 `delta` 个月，返回目标月份的 1 号。超出日期范围时原样返回 `first`，不会 panic。
pub fn shift_month(first: Date, delta: i32) -> Date {
    first
        .first_of_month()
        .checked_add(delta.months())
        .map(|d| d.first_of_month())
        .unwrap_or(first)
}

/// 月历网格，每周从星期一开始。`None` 表示月初/月末的空白格。
/// 长度始终是 7 的倍数。
pub fn month_grid(first: Date) -> Vec<Option<Date>> {
    let first = first.first_of_month();
    // 1 号之前需要补的空白格数量
    let lead = first.weekday().to_monday_zero_offset() as usize;

    let mut cells: Vec<Option<Date>> = vec![None; lead];
    cells.extend(
        (1..=first.days_in_month()).map(|day| Date::new(first.year(), first.month(), day).ok()),
    );
    // 末尾补空白格，凑满整周
    while !cells.len().is_multiple_of(7) {
        cells.push(None);
    }
    cells
}

/// 星期的中文名称。
pub fn weekday_zh(d: Date) -> &'static str {
    const NAMES: [&str; 7] = [
        "星期一",
        "星期二",
        "星期三",
        "星期四",
        "星期五",
        "星期六",
        "星期日",
    ];
    NAMES[d.weekday().to_monday_zero_offset() as usize]
}

/// 月份标题，如 `2026年12月`。
pub fn month_title_zh(first: Date) -> String {
    format!("{}年{}月", first.year(), first.month())
}

/// 日期标题，如 `2026年12月2日`。
pub fn date_title_zh(d: Date) -> String {
    format!("{}年{}月{}日", d.year(), d.month(), d.day())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn dec_2026_starts_on_tuesday_with_one_blank() {
        let grid = month_grid(date(2026, 12, 1));
        assert_eq!(grid.iter().take_while(|c| c.is_none()).count(), 1); // 与 HTML 设计稿一致
        assert_eq!(grid.len(), 35);
        assert_eq!(grid.iter().flatten().count(), 31);
        assert_eq!(weekday_zh(date(2026, 12, 2)), "星期三");
    }

    #[test]
    fn grid_accepts_any_day_of_the_month() {
        assert_eq!(
            month_grid(date(2026, 12, 17)),
            month_grid(date(2026, 12, 1))
        );
    }

    #[test]
    fn leap_february_has_29_days() {
        assert_eq!(month_grid(date(2024, 2, 1)).iter().flatten().count(), 29);
        assert_eq!(month_grid(date(2026, 2, 1)).iter().flatten().count(), 28);
        assert_eq!(month_grid(date(2024, 2, 1)).len() % 7, 0);
    }

    #[test]
    fn month_shift_crosses_year_boundaries() {
        assert_eq!(shift_month(date(2026, 12, 1), 1), date(2027, 1, 1));
        assert_eq!(shift_month(date(2027, 1, 1), -1), date(2026, 12, 1));
        assert_eq!(shift_month(date(2026, 3, 1), -14), date(2025, 1, 1));
        // 下个月天数较少时，不会卡在 31 号
        assert_eq!(shift_month(date(2026, 1, 31), 1), date(2026, 2, 1));
    }

    #[test]
    fn titles_are_chinese() {
        assert_eq!(month_title_zh(date(2026, 12, 1)), "2026年12月");
        assert_eq!(date_title_zh(date(2026, 12, 2)), "2026年12月2日");
    }

    #[test]
    fn day_key_is_iso() {
        assert_eq!(day_key(date(2026, 1, 5)), "2026-01-05");
    }

    #[test]
    fn setters_report_changes_and_clean_up() {
        let mut data = CalendarData::default();
        let day = date(2026, 12, 2);

        assert!(data.set_mark(day, Some(Mark::Star)));
        assert!(!data.set_mark(day, Some(Mark::Star))); // 没有变化 -> 无需写入
        assert!(data.set_entry(day, Some(Mark::Star), "带伞  \n"));
        assert_eq!(data.entry(day).note, "带伞"); // 去掉末尾空白

        assert!(data.set_mark(day, None));
        assert!(!data.set_entry(day, None, ""));
        assert!(data.days.is_empty()); // 空记录会从文件中彻底删除
    }

    #[test]
    fn note_requires_mark_and_removing_mark_clears_note() {
        let mut data = CalendarData::default();
        let day = date(2026, 12, 2);

        assert!(!data.set_entry(day, None, "笔记"));
        assert!(data.entry(day).is_empty());

        assert!(data.set_entry(day, Some(Mark::Circle), "笔记"));
        assert_eq!(data.entry(day).mark, Some(Mark::Circle));
        assert_eq!(data.entry(day).note, "笔记");

        assert!(data.set_mark(day, None));
        assert!(data.entry(day).is_empty());
    }

    #[test]
    fn month_entries_are_sorted_and_stay_within_the_month() {
        let mut data = CalendarData::default();
        for day in [
            date(2026, 12, 31),
            date(2026, 11, 30),
            date(2026, 12, 1),
            date(2027, 1, 1),
        ] {
            data.set_mark(day, Some(Mark::Star));
        }
        let days: Vec<Date> = data
            .month_entries(date(2026, 12, 15))
            .into_iter()
            .map(|(day, _)| day)
            .collect();
        assert_eq!(days, [date(2026, 12, 1), date(2026, 12, 31)]);
    }

    #[test]
    fn json_roundtrip_and_tolerates_missing_fields() {
        let mut data = CalendarData::default();
        data.set_entry(date(2026, 12, 2), Some(Mark::Highlight), "16:00 喝咖啡");

        let json = serde_json::to_string(&data).unwrap();
        assert!(json.contains("\"highlight\""));
        assert_eq!(serde_json::from_str::<CalendarData>(&json).unwrap(), data);

        // 旧文件或缺少字段的文件仍能读取
        let old: CalendarData =
            serde_json::from_str(r#"{"days":{"2026-12-01":{"note":"x"}}}"#).unwrap();
        assert_eq!(old.version, FORMAT_VERSION);
        assert_eq!(old.days["2026-12-01"].mark, None);
    }
}
