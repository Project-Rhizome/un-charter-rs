//! # 国际法宇宙扩展包 (`treaties`) 🌍📜🦀
//!
//! 除了《联合国宪章》本身，国际法体系还由一系列里程碑式的国际条约与公约共同支撑。
//! 本模块将这些经典国际法文件全部用 Rust 类型系统重新编译了一遍：
//!
//! - [`udhr`] — 1948《世界人权宣言》（Blanket Trait 全人类无条件赋权 & 第24条反 996 审计）
//! - [`vienna_diplomatic`] — 1961《维也纳外交关系公约》（无 `Debug` 的外交邮袋、馆舍不可侵犯、按值 `drop` 的 `PersonaNonGrata`）
//! - [`geneva`] — 1949《日内瓦公约》（编译期区分平民与军事目标、第17条战俘4字段回答、独立游戏红十字血包法务雷区）
//! - [`unclos`] — 1982《联合国海洋法公约》（精确海里分区、潜艇上浮检查、第121条岛屿/岩礁鉴定、公海海盗普遍管辖）
//! - [`outer_space`] — 1967《外层空间条约》& 1979《月球协定》（粉碎网购月球地契、轨道禁核、卫星砸牛棚绝对赔偿）
//! - [`paris_climate`] — 1969《维也纳条约法公约》(VCLT) & 2015《巴黎协定》（`Jus Cogens` 强行法自始无效、情势根本变更、退群12个月冷却期）
//! - [`antarctic`] — 1959《南极条约》（企鹅和平区 & 第4条领土主张法律冷冻柜）

pub mod antarctic;
pub mod geneva;
pub mod outer_space;
pub mod paris_climate;
pub mod udhr;
pub mod unclos;
pub mod vienna_diplomatic;
