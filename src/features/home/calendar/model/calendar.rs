//! 持有日历数据的 Entity，每次变更后写入 store。
//! 视图只调用 `set_mark` / `set_entry` 等方法，不关心文件细节。

use std::sync::Arc;

use gpui_kit::{Context, SharedString};
use jiff::civil::Date;

use super::super::utils::date_utils::{CalendarStore, StoreError};
use crate::domain::calendar::{CalendarData, DayEntry, Mark};

/// 日历的状态模型。
pub struct CalendarModel {
    data: CalendarData,
    store: Arc<dyn CalendarStore>,
    /// 最近一次读写错误（以横幅显示）。一切正常时为 `None`。
    error: Option<SharedString>,
    /// 内存中有尚未写入文件的修改（上次写入失败），下次保存时会重试。
    dirty: bool,
    /// 原文件存在但读不出来（如没有权限）。此时内存里是空日历，
    /// 一旦写入就会覆盖用户的全部数据，因此禁止保存。
    read_only: bool,
}

impl CalendarModel {
    /// 从 store 加载数据并整理；加载失败时记录错误。
    pub fn new(store: Arc<dyn CalendarStore>) -> Self {
        // 加载失败时仍以空日历打开应用，并把错误告知用户
        let (mut data, error) = match store.load() {
            Ok(data) => (data, None),
            Err(e) => (CalendarData::default(), Some(e)),
        };
        data.normalize();
        Self {
            data,
            store,
            // 损坏的文件已经改名备份，可以放心写入新文件；其他错误说明原文件还在原处
            read_only: matches!(&error, Some(e) if !matches!(e, StoreError::Corrupt { .. })),
            error: error.map(|e| e.to_string().into()),
            dirty: false,
        }
    }

    /// 读取某天的记录。
    pub fn entry(&self, date: Date) -> DayEntry {
        self.data.entry(date)
    }

    /// 最近一次读写错误。
    pub fn error(&self) -> Option<&SharedString> {
        self.error.as_ref()
    }

    /// 设置标记，有变化时才保存。
    pub fn set_mark(&mut self, date: Date, mark: Option<Mark>, cx: &mut Context<Self>) {
        if self.data.set_mark(date, mark) {
            self.persist(cx);
        }
    }

    /// 设置笔记，有变化时才保存。
    pub fn set_note(&mut self, date: Date, note: &str, cx: &mut Context<Self>) {
        if self.data.set_note(date, note) {
            self.persist(cx);
        }
    }

    /// 同时设置标记和笔记，返回是否执行了保存。
    /// 内容没有变化但上次写入失败时，也会重新保存。
    pub fn set_entry(
        &mut self,
        date: Date,
        mark: Option<Mark>,
        note: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let should_save = self.data.set_entry(date, mark, note) || self.dirty;
        if should_save {
            self.persist(cx);
        }
        should_save
    }

    /// 同步写入。JSON 文件很小，在 UI 线程写入可以接受；
    /// 数据量大时应像 API 层那样改用 `Tokio::spawn`。
    fn persist(&mut self, cx: &mut Context<Self>) {
        self.error = if self.read_only {
            Some(
                "启动时无法读取原有数据，为避免覆盖，本次修改不会保存。请检查文件后重启应用".into(),
            )
        } else {
            self.store
                .save(&self.data)
                .err()
                .map(|e| e.to_string().into())
        };
        self.dirty = self.error.is_some();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io,
        sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    };

    use gpui_kit::{AppContext as _, TestAppContext};
    use jiff::civil::date;

    use super::*;

    /// 可以控制读写是否失败的存储，并记录成功写入的次数。
    #[derive(Default)]
    struct FlakyStore {
        fail_load: bool,
        fail_save: AtomicBool,
        saves: AtomicUsize,
    }

    fn denied() -> StoreError {
        io::Error::from(io::ErrorKind::PermissionDenied).into()
    }

    impl CalendarStore for FlakyStore {
        fn load(&self) -> Result<CalendarData, StoreError> {
            if self.fail_load {
                return Err(denied());
            }
            Ok(CalendarData::default())
        }

        fn save(&self, _: &CalendarData) -> Result<(), StoreError> {
            if self.fail_save.load(Ordering::SeqCst) {
                return Err(denied());
            }
            self.saves.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    #[gpui_kit::test]
    fn unreadable_file_is_never_overwritten(cx: &mut TestAppContext) {
        let store = Arc::new(FlakyStore {
            fail_load: true,
            ..Default::default()
        });
        let model = cx.new(|_| CalendarModel::new(store.clone()));
        model.update(cx, |m, cx| {
            assert!(m.error().is_some());
            m.set_mark(date(2026, 12, 2), Some(Mark::Star), cx);
            assert!(m.error().is_some());
        });
        assert_eq!(store.saves.load(Ordering::SeqCst), 0);
    }

    #[gpui_kit::test]
    fn failed_save_is_retried_even_without_new_changes(cx: &mut TestAppContext) {
        let store = Arc::new(FlakyStore::default());
        store.fail_save.store(true, Ordering::SeqCst);
        let model = cx.new(|_| CalendarModel::new(store.clone()));
        let day = date(2026, 12, 2);
        model.update(cx, |m, cx| {
            let mut save = |m: &mut CalendarModel| m.set_entry(day, Some(Mark::Star), "笔记", cx);
            assert!(save(m));
            assert!(m.error().is_some());

            // 磁盘恢复后再次保存相同内容，应当真正写入
            store.fail_save.store(false, Ordering::SeqCst);
            assert!(save(m));
            assert!(m.error().is_none());

            // 已经写入成功，不再重复保存
            assert!(!save(m));
        });
        assert_eq!(store.saves.load(Ordering::SeqCst), 1);
    }
}
