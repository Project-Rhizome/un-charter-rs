//! # 其余主要机关：经社理事会、托管理事会、国际法院与秘书处
//! (Chapters X, XIII, XIV & XV)
//!
//! 本模块囊括了联合国宇宙中最具喜剧反差感的四大机关：
//! - **经社理事会 (ECOSOC)**：展示如何用 `Box<T>` 优雅解决“无限套娃委员会”导致的 `rustc E0072` 栈溢出。
//! - **托管理事会 (Trusteeship Council)**：1994年帕劳独立后光荣失业，贴着 `#[deprecated]` 在空房间里吃灰。
//! - **国际法院 (ICJ)**：法理无敌，判词优美，但执行时需经过安理会（第94条），然后……你懂的。
//! - **秘书处 (Secretariat)**：搭载无锁原子计数器 `AtomicU64`，支持多线程高并发表达“深切关切”，并握有第99条红色紧急按钮。

use std::sync::atomic::{AtomicU64, Ordering};

use crate::preamble::OfficialLanguage;

// ============================================================================
// 第十章：经济及社会理事会 (ECOSOC, Articles 61–72)
// ============================================================================

/// 递归官僚机构节点。
///
/// 如果不用 `Box<CommitteeNode>` 而是直接递归，`rustc` 会报错 `E0072: recursive type has infinite size`。
/// 用堆分配包裹后，联合国就可以安全地“成立委员会去研究是否成立下级委员会”而不会栈溢出！
#[derive(Debug, Clone)]
pub struct CommitteeNode {
    pub name: String,
    pub acronym: String,
    pub sub_committee: Option<Box<CommitteeNode>>,
}

impl CommitteeNode {
    /// 递归生成嵌套官僚机构树。
    pub fn spawn_bureaucracy_chain(depth: usize, topic: &str) -> Self {
        if depth <= 1 {
            return Self {
                name: format!("关于「{topic}」的最终落实施工小组（预算待批）"),
                acronym: "UN-IMPL-TBD".to_string(),
                sub_committee: None,
            };
        }
        Self {
            name: format!("第{depth}级评估委员会（负责评估是否设立第{}级委员会）", depth - 1),
            acronym: format!("UN-ECOSOC-SUB-{depth}"),
            sub_committee: Some(Box::new(Self::spawn_bureaucracy_chain(depth - 1, topic))),
        }
    }

    /// 统计套娃深度。
    pub fn depth(&self) -> usize {
        match &self.sub_committee {
            Some(child) => 1 + child.depth(),
            None => 1,
        }
    }
}

// ============================================================================
// 第十三章：托管理事会 (Trusteeship Council, Articles 86–91)
// ============================================================================

/// 托管理事会：联合国历史上唯一因为“任务 100% 圆满完成”而光荣下岗的主要机关！
///
/// 1994年10月1日，最后一个托管领土帕劳（Palau）宣布独立。
/// 1994年11月1日，托管理事会正式暂停运作，如今只在“有需要时”开会（即大概率直到宇宙热寂都不开会）。
#[deprecated(
    since = "1994.11.1",
    note = "最后一个托管领土帕劳已于1994年独立，本机关已完成历史使命，目前处于永久待机省电模式。"
)]
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TrusteeshipCouncil {
    pub last_active_year: u16,
    pub dust_thickness_mm: f64,
    pub chairs_in_empty_room: usize,
}

#[allow(deprecated)]
impl TrusteeshipCouncil {
    pub fn open_dusty_door() -> Self {
        Self {
            last_active_year: 1994,
            dust_thickness_mm: 32.5,
            chairs_in_empty_room: 5,
        }
    }

    /// 当前仍在托管的领土数量（编译期常量：0）。
    pub const fn active_trust_territories(&self) -> usize {
        0
    }

    /// 推开门喊一声“有人吗？”
    pub fn knock_on_door(&self) -> String {
        format!(
            "🕸️ [托管理事会大厅] 推开门，灰尘厚达 {:.1}mm。墙上贴着便签：“帕劳1994年独立了，我们已完成KPI提前下班，请勿打扰！”（现存托管地：{} 块）",
            self.dust_thickness_mm,
            self.active_trust_territories()
        )
    }
}

// ============================================================================
// 第十四章：国际法院 (ICJ, Articles 92–96)
// ============================================================================

/// 国际法院裁决结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcjDecision {
    /// 第96条：咨询意见（法理极其优雅，但没有任何强制约束力）。
    AdvisoryOpinion {
        question: String,
        opinion: String,
        years_deliberated: u8,
    },
    /// 第94条：诉讼判决（理论上具约束力，若败诉方赖账，胜诉方可向安理会申诉……然后大概率被否决）。
    ContentiousJudgment {
        case_name: String,
        winner: String,
        loser: String,
        enforced: bool,
        note: String,
    },
}

/// 设在荷兰海牙和平宫的国际法院。
#[derive(Debug, Default)]
pub struct InternationalCourtOfJustice {
    pub judges_count: usize,
}

impl InternationalCourtOfJustice {
    pub fn hague_peace_palace() -> Self {
        Self { judges_count: 15 }
    }

    /// 第96条：出具一份充满拉丁文法律术语的咨询意见。
    pub fn issue_advisory_opinion(&self, question: &str) -> IcjDecision {
        IcjDecision::AdvisoryOpinion {
            question: question.to_string(),
            opinion: format!(
                "经本院 {} 位大法官历时 3 年严谨研判（引用了 47 条拉丁文格言），我们认为针对「{question}」应遵循 pacta sunt servanda（条约必须遵守）。注：本意见仅供诚挚参考。",
                self.judges_count
            ),
            years_deliberated: 3,
        }
    }

    /// 第94条：审理国与国之间的诉讼，并模拟去安理会申请强制执行的现实剧情。
    pub fn adjudicate_and_enforce(
        &self,
        case_name: &str,
        plaintiff: &str,
        defendant: &str,
        defendant_has_p5_backing: bool,
    ) -> IcjDecision {
        if defendant_has_p5_backing {
            IcjDecision::ContentiousJudgment {
                case_name: case_name.to_string(),
                winner: plaintiff.to_string(),
                loser: defendant.to_string(),
                enforced: false,
                note: format!(
                    "⚖️ 国际法院判 {plaintiff} 胜诉！{defendant} 表示拒绝履行；{plaintiff} 依第94条第2项申诉至安理会……随后被后台常任理事国一票否决。判决书已精美装裱。"
                ),
            }
        } else {
            IcjDecision::ContentiousJudgment {
                case_name: case_name.to_string(),
                winner: plaintiff.to_string(),
                loser: defendant.to_string(),
                enforced: true,
                note: format!(
                    "⚖️ 国际法院判 {plaintiff} 胜诉！双方友好握手，和平划定边界，国际法高光时刻！"
                ),
            }
        }
    }
}

// ============================================================================
// 第十五章：秘书处 (The Secretariat, Articles 97–101)
// ============================================================================

/// 秘书长发出的“深切关切”回执。
#[derive(Debug, Clone)]
pub struct ConcernReceipt {
    pub serial_number: u64,
    pub topic: String,
    pub statement: String,
}

/// 第99条：秘书长红色紧急警报！
///
/// 宪章第99条赋予秘书长罕见的政治武器：“秘书长得将其所认为可能威胁国际和平及安全之任何事件，提请安全理事会注意。”
#[derive(Debug, Clone)]
pub struct Article99Alert {
    pub invocation_number: u64,
    pub crisis: String,
    pub warning: String,
}

/// 联合国秘书长（搭载无锁并发引擎 `AtomicU64`，支持每秒百万级并发“深切关切”）。
#[derive(Debug)]
pub struct SecretaryGeneral {
    pub name: String,
    concerns_counter: AtomicU64,
    article_99_counter: AtomicU64,
}

impl SecretaryGeneral {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            concerns_counter: AtomicU64::new(0),
            article_99_counter: AtomicU64::new(0),
        }
    }

    /// 表达一次带编号和新闻稿的“深切关切”。
    pub fn express_deep_concern(&self, topic: &str) -> ConcernReceipt {
        let serial = self.concerns_counter.fetch_add(1, Ordering::Relaxed) + 1;
        ConcernReceipt {
            serial_number: serial,
            topic: topic.to_string(),
            statement: format!(
                "🎤 [秘书长 {} | 深切关切 #{}] 我对「{topic}」局势深表关切，呼吁各方立刻回到谈判桌前，避免局势进一步升级！",
                self.name, serial
            ),
        }
    }

    /// 极速零分配版“深切关切”，专门用于性能基准测试（Blazingly Fast Diplomacy™）。
    #[inline(always)]
    pub fn express_deep_concern_blazingly_fast(&self) -> u64 {
        self.concerns_counter.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn total_concerns_expressed(&self) -> u64 {
        self.concerns_counter.load(Ordering::Relaxed)
    }

    /// 按下罕见的第99条红色按钮！
    pub fn invoke_article_99(&self, crisis: &str) -> Article99Alert {
        let count = self.article_99_counter.fetch_add(1, Ordering::SeqCst) + 1;
        Article99Alert {
            invocation_number: count,
            crisis: crisis.to_string(),
            warning: format!(
                "🚨 [第99条紧急警报 #{count}] 秘书长 {} 罕见动用宪章第99条：正式提请安理会立即召开紧急会议审议「{crisis}」！（安理会是否会再次陷入否决死锁？敬请期待！）",
                self.name
            ),
        }
    }

    /// 将核心外交金句“我深表关切”同步翻译为联合国六种正式工作语言（第111条）。
    pub fn deep_concern_in_six_languages() -> [(OfficialLanguage, &'static str); 6] {
        [
            (OfficialLanguage::Chinese, "我对此表示深切关切。"),
            (OfficialLanguage::English, "I am deeply concerned about this development."),
            (OfficialLanguage::French, "Je suis profondément préoccupé par cette situation."),
            (OfficialLanguage::Russian, "Я глубоко обеспокоен сложившейся ситуацией."),
            (OfficialLanguage::Spanish, "Estoy profundamente preocupado por esta situación."),
            (OfficialLanguage::Arabic, "أشعر بقلق عميق إزاء هذه التطورات."),
        ]
    }
}
