//! 笔记日历功能：模型、数据服务、存储与视图。

pub mod model;
pub mod services;
pub mod utils;
pub mod view;

use std::sync::Arc;

use gpui_kit::{App, AppContext, Entity};

use model::calendar::CalendarModel;
use utils::date_utils::CalendarStore;

/// 用指定的存储实现创建日历模型。
pub fn new_calendar_model(store: Arc<dyn CalendarStore>, cx: &mut App) -> Entity<CalendarModel> {
    cx.new(|_| CalendarModel::new(store))
}
