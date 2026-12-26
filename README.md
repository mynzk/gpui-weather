# gpui-weather

用 Rust 和 GPUI（[gpui-kit](https://crates.io/crates/gpui-kit)）编写的桌面天气应用「晴历」，同时也是一个 GPUI 学习项目。

## 功能

- 当前天气：气温、体感、空气质量、气压、能见度、湿度，背景随天气和昼夜变化
- 今日时间线：早上 / 中午 / 下午 / 晚上的天气、风力和紫外线建议
- 逐小时（未来 24 小时）与逐日（未来 16 天）预报
- 城市切换：常用城市列表 + 联网搜索，下次启动时恢复上次的选择
- 笔记日历：给日期做标记、写笔记，并查看当天的预报和当月的全部记录
- 外观：浅色、深色或跟随系统

天气数据来自 [Open-Meteo](https://open-meteo.com/)，不需要 API Key。

## 运行

```bash
cargo run              # 开发版本
cargo run --release    # 发布版本
```

## 测试

```bash
cargo test                                  # 单元测试与界面测试，不联网
cargo test live -- --ignored --nocapture    # 访问真实接口的测试
```

### 检查界面

`gpui-kit` 的 `driver` 功能可以用命令操作真实窗口并截图。设置单独的 `HOME`，以免改动自己的数据：

```bash
printf 'wait 3000\nclick id:nav-daily\nscreenshot /tmp/daily.png\nquit\n' \
  | HOME=$(mktemp -d) GPUI_KIT_DRIVER=stdin ./target/debug/gpui-weather
```

运行前先用 `cargo build --features gpui-kit/driver` 构建。

## 本地数据

所选城市（`city.json`）、设置（`settings.json`）和日历笔记（`calendar.json`）保存在系统用户数据目录下的
`gpui-weather` 文件夹中，例如 macOS 上是 `~/Library/Application Support/gpui-weather/`。

## 目录结构

```
src/
├── main.rs        应用入口
├── assets.rs      静态资源（图标、图片）
├── domain/        领域模型：天气、城市、日历
├── repository/    数据仓库：Open-Meteo 接口、本地保存的城市和设置
├── features/      功能界面：总览、逐小时、逐日、地点、设置、笔记日历
└── shared/        基础设施：API 请求与查询缓存、Tokio 桥接、主题、通用 UI
```
