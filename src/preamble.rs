//! # 序言 (Preamble)
//!
//! > "我联合国人民同兹决心：欲免后世再遭今代人类两度身历惨不堪言之战祸……"
//!
//! 1945年的原版宪章是用自然语言（一种动态类型、充满未定义行为且无借用检查器的语言）写成的。
//! 本模块使用 Rust 类型系统在编译期尽可能防止 `ScourgeOfWar`（战祸）的发生。

use std::fmt;

/// 宪章签署日期：1945年6月26日，旧金山。
pub const CHARTER_SIGNED_DATE: &str = "1945-06-26 (San Francisco)";

/// 宪章生效日期：1945年10月24日（联合国日）。
pub const CHARTER_EFFECTIVE_DATE: &str = "1945-10-24";

/// 第111条：宪章共有 6 种同等作准的正式语文（1973年后阿拉伯语加入联大及安理会正式语文）。
pub const OFFICIAL_LANGUAGES_COUNT: usize = 6;

/// 第111条（及相关扩展）：联合国六种正式工作语言。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfficialLanguage {
    Arabic,
    Chinese,
    English,
    French,
    Russian,
    Spanish,
}

impl fmt::Display for OfficialLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Arabic => "العربية (AR)",
            Self::Chinese => "中文 (ZH)",
            Self::English => "English (EN)",
            Self::French => "Français (FR)",
            Self::Russian => "Русский (RU)",
            Self::Spanish => "Español (ES)",
        };
        write!(f, "{label}")
    }
}

/// 序言核心错误类型：战祸 (The Scourge of War)。
///
/// 标注了 `#[must_use]` —— 忽略战祸不仅会触发编译器警告，还会导致全球运行时 `panic!`。
/// 标注了 `#[non_exhaustive]` —— 因为人类总能发明新的搞事方式。
#[must_use = "忽略 ScourgeOfWar（战祸）将会导致全球运行时 panic！请至少表达一下深切关切。"]
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScourgeOfWar {
    /// 经典的边界 `&mut Territory` 借用冲突。
    BorderDispute(String),
    /// 冷战死锁：两个线程互相等待对方释放互斥锁，持续 45 年。
    ColdWarDeadlock,
    /// 贸易关税螺旋溢出 (`u128::MAX` 警告)。
    TradeTariffSpiral,
    /// 极端危险的文化冲突（例如：披萨上能不能放菠萝）。
    CulinaryHeresy(String),
    /// 1945年遗留的技术债未及时重构。
    UnresolvedHistoricalTechDebt,
}

impl fmt::Display for ScourgeOfWar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BorderDispute(region) => write!(f, "领土借用冲突：[{region}] 出现多重可变引用"),
            Self::ColdWarDeadlock => write!(f, "冷战死锁：安理会互斥锁自 1947 年起互相等待"),
            Self::TradeTariffSpiral => write!(f, "关税整数溢出：互加关税导致算术 panic"),
            Self::CulinaryHeresy(dish) => write!(f, "文明冲突警告：关于「{dish}」的争议威胁国际和平"),
            Self::UnresolvedHistoricalTechDebt => write!(f, "历史技术债：1945年遗留条款尚未删除"),
        }
    }
}

impl std::error::Error for ScourgeOfWar {}

/// 联合国宪章序言构造器。
#[derive(Debug, Clone)]
pub struct Preamble {
    pub determinations: Vec<&'static str>,
    pub ends: Vec<&'static str>,
}

impl Preamble {
    /// 初始化 1945 年旧金山原版序言配置。
    pub fn san_francisco_1945() -> Self {
        Self {
            determinations: vec![
                "欲免后世再遭今代人类两度身历惨不堪言之战祸（防止全局 panic!）",
                "重申基本人权、人格尊严与价值，以及男女与大小各国平等权利之信念",
                "创造适当环境，俾克维持正义，尊重由条约与国际法其他渊源而起之义务",
                "促成大自由中之社会进步及较善之民生",
            ],
            ends: vec![
                "力行容恕，彼此以善邻之道，和睦相处",
                "集中力量，以维持国际和平及安全（无畏并发，Zero Data Races）",
                "接受原则，确立方法，以保证非为公共利益，不得使用武力（禁止裸 unsafe）",
                "运用国际机构，以促成全球人民经济及社会之进展",
            ],
        }
    }

    /// 尝试挽救后世免于战祸。
    ///
    /// 剧透：大多数情况下只能先返回一个深切关切，或者把错误冒泡给安理会。
    pub fn save_succeeding_generations(&self, threat: ScourgeOfWar) -> Result<&'static str, ScourgeOfWar> {
        match threat {
            ScourgeOfWar::CulinaryHeresy(_) => {
                Ok("已启动紧急美食外交：建议将争议提交联大第六委员会慢慢吵三年。")
            }
            other => Err(other),
        }
    }
}
