//! 一天中的时段。

/// 天气时间线划分的四个时段。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Period {
    Morning,
    Noon,
    Afternoon,
    Evening,
}

impl Period {
    /// 界面上显示的时段名称。
    pub fn label(self) -> &'static str {
        match self {
            Period::Morning => "早上",
            Period::Noon => "中午",
            Period::Afternoon => "下午",
            Period::Evening => "晚上",
        }
    }
}
