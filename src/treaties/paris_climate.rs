//! # 《维也纳条约法公约》(VCLT, 1969) & 《巴黎协定》(Paris Agreement, 2015)
//!
//! 两个最具“元规则（Meta）”和现代多边博弈色彩的国际法里程碑：
//!
//! ## 1. 《维也纳条约法公约》(1969) —— “条约的条约”
//! - **第26条 (`Pacta sunt servanda`)**：凡有效之条约对其各当事国有拘束力，必须善意履行。
//! - **第53条 (`Jus Cogens` 国际法强行法)**：任何条约如果在缔结时与国际法强行规范（如禁止奴隶制、禁止灭绝种族、禁止侵略）抵触，**自始绝对无效 (`VoidAbInitio`)**！
//! - **第62条 (`Rebus sic stantibus` 情势根本变更)**：条约界最著名的紧急逃生舱口。
//!
//! ## 2. 《巴黎协定》(2015) —— 温控与国家自主贡献 (NDC)
//! - 全球升温控制在远低于 2°C 并努力限制在 1.5°C 以内；
//! - 采用自下而上的 NDC 承诺 + “透明度点名批评（Naming & Shaming）”机制；
//! - **第28条退出冷却期**：哪怕你想退群，正式递交退出通知后也得等整整 **12 个月** 才能生效！

use std::fmt;

/// 条约核心条款内容分类（用于第53条强行法校验）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreatySubject {
    FreeTradeZone,
    MutualVisaExemption,
    JointAntarcticResearch,
    /// 违反国际法强行法 (Jus Cogens) 的非法条约内容！
    SecretAggressionPact,
    LegalizePiracyOrSlavery,
}

/// 维也纳条约法公约错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcltError {
    /// 第53条：与国际法强行法 (Jus Cogens) 抵触，条约自始绝对无效！
    Article53JusCogensVoidAbInitio {
        treaty_name: String,
        violation: TreatySubject,
    },
}

impl fmt::Display for VcltError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Article53JusCogensVoidAbInitio {
                treaty_name,
                violation,
            } => write!(
                f,
                "⛔ [VCLT 第53条强行法拦截] 条约《{treaty_name}》包含 {:?}，抵触国际法强行规范 (Jus Cogens)，依法自始绝对无效 (Void Ab Initio)！",
                violation
            ),
        }
    }
}

impl std::error::Error for VcltError {}

/// 一项经过 VCLT 第53条校验、合法生效的国际条约。
#[derive(Debug, Clone)]
pub struct ValidTreaty {
    pub name: String,
    pub parties: Vec<String>,
    pub subject: TreatySubject,
}

impl ValidTreaty {
    /// 缔结条约：自动执行第53条强行法 (Jus Cogens) 校验！
    pub fn ratify(
        name: impl Into<String>,
        parties: Vec<String>,
        subject: TreatySubject,
    ) -> Result<Self, VcltError> {
        let name = name.into();
        match subject {
            TreatySubject::SecretAggressionPact | TreatySubject::LegalizePiracyOrSlavery => {
                Err(VcltError::Article53JusCogensVoidAbInitio {
                    treaty_name: name,
                    violation: subject,
                })
            }
            valid => Ok(Self {
                name,
                parties,
                subject: valid,
            }),
        }
    }

    /// 第26条：Pacta sunt servanda（条约必须遵守）。
    pub fn enforce_pacta_sunt_servanda(&self) -> String {
        format!(
            "📜 [VCLT 第26条 Pacta Sunt Servanda] 条约《{}》对缔约方 [{}] 具有完全约束力，各方必须善意履行！",
            self.name,
            self.parties.join("、")
        )
    }

    /// 第62条：尝试援引“情势根本变更”逃生舱。
    pub fn invoke_article_62_rebus_sic_stantibus(&self, unforeseen_event: &str) -> String {
        format!(
            "🌪️ [VCLT 第62条 情势根本变更] 缔约方就《{}》申请紧急退约！理由：「签约时谁也没料到会发生『{unforeseen_event}』！」（注：国际法院对此门槛审查极严，大概率驳回）",
            self.name
        )
    }
}

// ============================================================================
// 《巴黎协定》(Paris Agreement, 2015)
// ============================================================================

/// 国家自主贡献承诺（NDC — Nationally Determined Contribution）。
#[derive(Debug, Clone)]
pub struct ParisNdcPledge {
    pub state: String,
    pub net_zero_target_year: u16,
    pub current_emissions_trend: &'static str,
    pub withdrawal_notice_months_left: Option<u8>,
}

impl ParisNdcPledge {
    pub fn submit(state: impl Into<String>, net_zero_target_year: u16) -> Self {
        Self {
            state: state.into(),
            net_zero_target_year,
            current_emissions_trend: "口头承诺雄心勃勃，实际曲线正在努力拐弯",
            withdrawal_notice_months_left: None,
        }
    }

    /// 全球盘点（Global Stocktake）：巴黎协定没有罚款，主打一个“透明度公开处刑”。
    pub fn global_stocktake_report(&self) -> String {
        format!(
            "🌱 [巴黎协定全球盘点] {} 承诺于 {} 年实现碳中和（现状：{}）。本协定罚款金额 = $0，采用国际社会集体目光注视（Naming & Shaming）督促履约！",
            self.state, self.net_zero_target_year, self.current_emissions_trend
        )
    }

    /// 第28条：提交退约通知 —— 必须等待整整 12 个月冷却期！
    pub fn initiate_article_28_withdrawal(&mut self) -> String {
        self.withdrawal_notice_months_left = Some(12);
        format!(
            "⏳ [巴黎协定 第28条退群冷却期] {} 已向联合国交存退约通知！根据第28条第2项，退约须在交存通知满 12 个月后方可生效（防止一时冲动反复横跳）。",
            self.state
        )
    }
}
