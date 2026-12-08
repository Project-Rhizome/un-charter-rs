<div align="center">

# （整活向）我用RUST重写了国际法

<img src="assets/rust-un-emblem.svg" alt="Rust × UN Emblem" width="320" />

*Figure 1: 新一代内存安全多边主义架构徽章（Rust × United Nations Institutional Crest, `v1945.10.24`）*

[![Edition](https://img.shields.io/badge/Rust-2024%20Edition-orange?logo=rust)](https://www.rust-lang.org/)
[![Charter Version](https://img.shields.io/badge/Charter-v1945.10.24-009EDB)](https://www.un.org/en/about-us/un-charter)
[![Dependencies](https://img.shields.io/badge/External%20Deps-0%20(Zero%20Sanction%20Risk)-brightgreen)](#)
[![Disputes Resolved](https://img.shields.io/badge/Disputes%20Resolved-0%20(Spec%20Compliant)-lightgrey)](#4-实验评测与性能基准evaluation--benchmarks)

</div>

---

## 摘要（Abstract）

传统国际法体系（以 1945 年《联合国宪章》及后续核心多边公约群为代表）长期采用自然语言这一**弱类型、动态解释、缺乏借用检查、且充满历史未定义行为（Undefined Behavior）**的遗产级技术栈编写。经过近八十年的全球生产环境高负载运行，该体系已暴露出若干难以通过外交照会热修复的结构性缺陷：

1. **领土所有权的数据竞争（Territorial Data Races）**：多个主权实体可同时对同一块争议领土声明排他性可变控制权，导致运行时边界溢出与武装冲突；
2. **国内管辖权的非授权越界访问**：缺乏语言级可见性隔离（Visibility Encapsulation），致使第2条第7项“不干涉内政”原则经常沦为注释级约束；
3. **非对称运行时开销与死代码堆积**：联大决议虽具备崇高道义价值，却存在纸张打印 I/O 开销与“物理强制力恒为 0”不匹配的问题；同时，托管理事会（自 1994 年帕劳独立后）与军事参谋团（自 1947 年冷战死锁后）等历史遗留组件长期占用制度上下文却永不调度；
4. **表决机制中的不可控死锁与隐式惯例**：安理会第27条文本与 1946 年后“五常弃权不算否决”的实际运行语义存在偏差（国际法界的 Hyrum's Law），且第108条修宪机制构成经典的自锁死循环（Catch-22 Deadlock）；
5. **高并发危机响应瓶颈**：传统人工起草“深切关切™”新闻稿的吞吐量极低，难以应对 21 世纪高频多发的全球性突发事件。

针对上述问题，本研究提出并实现了新一代内存安全国际法参考实现——**`un-charter-rs`**（Rust 2024 Edition，零第三方依赖）。新 Rust 国际法通过系统性地引入**所有权与借用检查器（Borrow Checker）**、**不可伪造权限令牌（Capability Tokens）**、**类型状态机（Typestate Pattern）**、**Blanket Trait 自动无条件赋权**、**`unsafe trait` 显式历史不变量隔离**以及**无锁原子并发原语（`AtomicU64`）**，在**编译期**根除了领土双重可变借用与平民误伤等高危违宪行为，并在完整保持 1945 原版语义兼容性的前提下，将“深切关切™”的并发吞吐量提升至 **71.74 百万次/秒**。

---

## 1. 问题定义与架构映射（Problem Statement & Architecture）

传统自然语言国际法与 `un-charter-rs` 在核心机制上的对应关系如下表所示：

| 传统国际法体系痛点（1945–2015） | 新 Rust 国际法解法（`un-charter-rs`） | 工程保障级别 |
| :--- | :--- | :--- |
| **领土完整与禁止使用武力**（宪章第2条第4项） | `Territory` 受借用检查器保护（共享 `&Territory` 和平访问，排他 `&mut Territory` 禁止双写）；动武须持 `PeacekeepingMandate` / `SelfDefenseToken` | **编译期强制（`E0499`）** |
| **不干涉内政原则**（宪章第2条第7项） | 内政数据封装于私有字段 `domestic_affairs`，外部 crate 无法直接读取或修改 | **编译期可见性隔离** |
| **联大表决、欠费停权与零强制力**（第18–19条） | 整数精确校验 2/3 多数（议事规则第86条排除弃权）、第19条欠费自动锁票；`NonBindingResolution::enforce()` 实现零运行时强制开销 | **类型安全 + 零成本抽象** |
| **五常特权与第27条表决机制**（第五章） | `unsafe trait PermanentFivePrivilege` 显式标注 1945 二战胜利不变量；区分程序免否决与实质一票否决，并还原 1946 弃权惯例 | **显式 `unsafe` 边界审计** |
| **第七章危机升级越级风险**（第39–42条） | `ChapterVIIEscalation<Stage>` Typestate 状态机：强制按 `第39条定性 → 第41条制裁 → 第42条武力授权` 依次流转 | **编译期状态机验证** |
| **无限套娃委员会导致官僚栈溢出**（经社理事会） | 使用堆分配 `Box<CommitteeNode>` 打破 `rustc E0072` 无限大小递归限制 | **内存安全递归** |
| **长期休眠的历史遗产机关**（托管理事会/军事参谋团） | 诚实标注 `#[deprecated(since = "1994.11.1")]` 与 `#[deprecated(since = "1947.0.0")]`，并通过 Cargo feature flag 隔离 1945 敌国条款 | **编译器废弃告警治理** |
| **第108条修宪 Catch-22 死锁**（第十八章） | 尝试取消五常否决权将确定性地返回 `Err(AmendmentError::TurkeysDoNotVoteForThanksgiving)` | **显式 `Result` 错误建模** |
| **国际人道法区分原则**（1949《日内瓦公约》） | `Civilian` 与 `FieldMedic` 永不实现 `LawfulMilitaryTarget`，锁定平民无法通过类型检查 | **编译期强制（`E0277`）** |
| **外交邮袋泄密与无理由驱逐**（1961《维也纳外交关系公约》） | `DiplomaticBag<T>` 刻意不实现 `Debug` 防止 X 光透视；`declare_persona_non_grata(self)` 通过按值移动直接 `drop` 外交官生命周期 | **所有权与 Trait 约束** |

---

## 2. 编译期形式化安全证明（Compile-Time Guarantees）

与传统国际法仅能在事后召开紧急会议谴责不同，本项目利用 `rustc` 实现了两项**编译期硬性国际法拦截**（均已作为 `compile_fail` 文档测试纳入 `cargo test` 持续验证）：

### 证明 A：借用检查器保卫领土完整（《联合国宪章》第2条第4项）

```rust,compile_fail
use un_charter_rs::sovereignty::Territory;

let mut disputed_island = Territory::new("企鹅无人岛", 42, "企鹅王国");

// 两个主权实体试图同时获取同一领土的排他可变引用 (&mut Territory) —— 违宪！
let claim_a = &mut disputed_island;
let claim_b = &mut disputed_island; // 💥 编译失败 E0499：违反宪章第2条第4项！

claim_a.exercise_sovereignty("建灯塔");
claim_b.exercise_sovereignty("建WiFi基站");
```

### 证明 B：类型系统强制执行国际人道法（1949《日内瓦公约》）

```rust,compile_fail
use un_charter_rs::treaties::geneva::{Civilian, validate_target};

let bystander = Civilian { name: "买菜路人".to_string() };
validate_target(&bystander); // 💥 编译失败 E0277：Civilian 未实现 LawfulMilitaryTarget！
```

---

## 3. 国际法宇宙模块全景（System Modules）

本项目除完整覆盖《联合国宪章》核心章节外，还内置了 **7 部里程碑式国际法公约** 的强类型实现：

### 核心内核：《联合国宪章》
- `src/preamble.rs` — 序言、六种正式工作语言（第111条）与 `#[must_use]` 的 `ScourgeOfWar` 错误类型
- `src/sovereignty.rs` — 第一、二章：借用检查领土、私有内政、8 级外交关切状态表、不可伪造武力令牌
- `src/general_assembly.rs` — 第四章：联大表决（第18条三分之二多数、第19条欠费停权、零成本 `.enforce()`）
- `src/security_council.rs` — 第五、六、七章：五常 `unsafe trait`、第27条程序/实质分流、第七章 Typestate 升级、第47条咖啡参谋团、第51条自卫权
- `src/organs.rs` — 第十、十三、十四、十五章：经社理事会 `Box` 递归委员会、1994 退役托管理事会、海牙国际法院（含第94条被否决剧情）、高并发无锁秘书长（含第99条红按钮）
- `src/amendment.rs` — 第十七、十八章：第108条火鸡感恩节死锁 & `legacy_1945_enemy_states_clause` Cargo Feature Flag

### 国际法公约扩展包（`src/treaties/`）
1. **1948《世界人权宣言》(`udhr.rs`)**：Blanket Impl 全人类无条件赋权 + 第24条反 996 休息权审计；
2. **1961《维也纳外交关系公约》(`vienna_diplomatic.rs`)**：无 `Debug` 的外交邮袋、馆舍不可侵犯、第31条违停罚单豁免、按值 `drop` 的 `PersonaNonGrata`；
3. **1949《日内瓦公约》(`geneva.rs`)**：编译期平民保护、第三公约第17条战俘 4 字段问答、独立游戏血包画白底红十字法务雷区审查；
4. **1982《联合国海洋法公约》(`unclos.rs`)**：12/24/200 海里精确分区、第20条领海潜艇上浮检查、第121条第3项“岛屿 vs 岩礁”鉴定、第105条公海海盗普遍管辖；
5. **1967《外层空间条约》& 1979《月球协定》(`outer_space.rs`)**：粉碎 29.99 美元网购月球地契、第4条轨道禁核、1972 空间残骸砸牛棚绝对赔偿、坐冷板凳的 `#[deprecated]` 月球协定；
6. **1969《维也纳条约法公约》& 2015《巴黎协定》(`paris_climate.rs`)**：第53条 `Jus Cogens` 强行法拦截自始无效条约、第62条情势根本变更、巴黎协定 NDC 零罚款盘点与第28条 12 个月退群冷却期；
7. **1959《南极条约》(`antarctic.rs`)**：企鹅非军事无核区 + 第4条不可变 `FrozenTerritorialClaim` 领土主张冷冻柜。

---

## 4. 实验评测与性能基准（Evaluation & Benchmarks）

### 4.1 正确性与形式化验证
在 Windows x86_64 (`rustc 1.96.1`, Edition 2024) 环境下执行 `cargo test`：
- **集成测试**：10 / 10 全部通过（覆盖宪章全部主要机关与 7 部国际公约）；
- **文档测试**：3 / 3 全部通过（含 **2 项 `compile_fail` 编译期违宪拦截证明**）。

### 4.2 多线程“深切关切™”吞吐量基准测试
在 20 核 CPU 环境下执行 `cargo run --release -- --bench`，利用 `std::thread::scope` 与无锁 `AtomicU64` 对 `SecretaryGeneral::express_deep_concern_blazingly_fast()` 进行 4,000 万次并发压测：

| 指标（Metric） | 实测结果（Measured Value） | 学术评估结论 |
| :--- | :---: | :--- |
| 并发规模 | 20 OS Threads | 无畏并发（Zero Data Races） |
| 累计“深切关切™”输出量 | 40,000,000 次 | 零堆分配（Zero Heap Allocation） |
| 总耗时 | 0.558 秒 | 显著优于传统人工新闻发布会 |
| **峰值外交吞吐量** | **71.74 百万次 / 秒** | **Blazingly Fast Diplomacy™** |
| 实际解决的国际争端数 | **0 起** | **100% 兼容 1945 原版语义规范** |

---

## 5. 复现指南与交互运行（Reproducibility & Usage）

本项目遵循严格的多边独立原则，**零外部 crate 依赖**，开箱即编译：

```bash
# 1. 运行七幕爆笑《联合国宪章》全流程演示剧场（默认模式）
cargo run

# 2. 运行《国际法宇宙大巡礼》（一次性演练 7 大经典国际公约）
cargo run -- --treaties

# 3. 启动交互式“联合国秘书长模拟器”（亲自体验联大表决、五常否决、第99条红按钮与第108条修宪）
cargo run -- -i

# 4. 复现多线程“深切关切™”极限吞吐量基准测试
cargo run --release -- --bench

# 5. 运行全部单元测试及两项 compile_fail 编译期违宪证明
cargo test

# 6. （可选）激活 1945 年历史遗留技术债 Feature Flag（第53/107条敌国条款）
cargo run --features legacy_1945_enemy_states_clause
```

---

## 6. 局限性与未来工作（Limitations & Future Work）

1. **主版本号冻结问题**：受限于《联合国宪章》第108条的 Catch-22 修宪死锁，本项目版本号可能将长期停留在 `1945.10.24`，短期内无法发布包含 Breaking Changes（如移除 `PermanentFivePrivilege`）的 `v2.0.0`。
2. **太阳系扩展性**：随着火星土豆田开发与小行星采矿进入工程阶段，如何在不触发 `SpaceLawError::ArticleIINonAppropriation` 的前提下设计跨行星异步外交协议（`async fn`），仍有待后续研究。
3. **免责声明**：本项目为纯粹的软件工程与国际法科普向整活项目，任何国家、国际组织或独立游戏开发者请勿将 `cargo run` 的控制台输出作为海牙国际法院的正式出庭抗辩证据。
