//! # `un-charter-rs` — 用 Rust 重写《联合国宪章》🌍🦀
//!
//! > **Blazingly Fast™ · Memory-Safe Geopolitics · Zero-Cost Diplomacy · Fearless Peacekeeping**
//!
//! 1945年的《联合国宪章》存在诸多经典软件工程问题：
//! - 领土归属缺乏借用检查，容易出现数据竞争（Data Races）与边界溢出；
//! - “深切关切”缺乏无锁高并发支持；
//! - 联大决议虽然没有强制执行力，却还要耗费大量纸张（本 crate 将其优化为真正的零成本抽象）；
//! - 托管理事会自 1994 年起已是死代码（Dead Code），却一直没加 `#[deprecated]`；
//! - 军事参谋团自 1947 年起持续死锁。
//!
//! ## 编译期领土完整证明（第2条第4项）
//!
//! 得益于 Rust 的借用检查器，任何试图让两个国家**同时持有同一块领土的可变引用**的侵略行为，
//! 都将在编译期直接报错 `E0499`，连 `main()` 都进不去：
//!
//! ```compile_fail
//! use un_charter_rs::sovereignty::Territory;
//!
//! let mut disputed_island = Territory::new("企鹅无人岛", 42, "企鹅王国");
//!
//! // 两个大国试图同时获取领土的排他可变借用（&mut Territory）——违宪！
//! let claim_a = &mut disputed_island;
//! let claim_b = &mut disputed_island; // 💥 编译错误 E0499：违反宪章第2条第4项！
//!
//! claim_a.exercise_sovereignty("建灯塔");
//! claim_b.exercise_sovereignty("建WiFi基站");
//! ```
//!
//! 而和平外交访问（共享不可变引用 `&Territory`）则完全符合宪章精神，允许任意并发：
//!
//! ```rust
//! use un_charter_rs::sovereignty::Territory;
//!
//! let island = Territory::new("企鹅无人岛", 42, "企鹅王国");
//! let visit_a = island.diplomatic_visit("挪威");
//! let visit_b = island.diplomatic_visit("智利");
//! assert!(visit_a.contains("和平友好访问"));
//! assert!(visit_b.contains("和平友好访问"));
//! ```
//!
//! ## 编译期国际人道法保护（1949《日内瓦公约》）
//!
//! `Civilian`（平民）与 `FieldMedic`（医护人员）从未实现 `LawfulMilitaryTarget`，
//! 因此任何试图锁定平民的行为同样会在**编译期**被 `rustc` 直接击毙：
//!
//! ```compile_fail
//! use un_charter_rs::treaties::geneva::{Civilian, validate_target};
//!
//! let bystander = Civilian { name: "买菜路人".to_string() };
//! validate_target(&bystander); // 💥 编译错误 E0277：违反日内瓦公约！
//! ```

pub mod amendment;
pub mod general_assembly;
pub mod organs;
pub mod preamble;
pub mod security_council;
pub mod sovereignty;
pub mod treaties;
