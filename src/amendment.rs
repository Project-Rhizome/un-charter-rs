//! # 第十七章（敌国条款技术债）& 第十八章（宪章修正案 Catch-22 死锁）
//! (Chapters XVII & XVIII — Articles 53, 107, 108, 109)
//!
//! ## 国际法界最著名的递归死锁（第108条）
//! 想修改《联合国宪章》（比如取消五常否决权）？
//! 根据第108条，修正案必须：
//! 1. 获得联大会员国三分之二表决通过；
//! 2. 获得三分之二会员国批准——**并且必须包括全体安全理事会常任理事国（P5）！**
//!
//! 换句话说：想取消五常的一票否决权，需要五常**一致同意不行使一票否决权**。
//! 这在计算机科学里被称为“用死锁保护的不可变常量（Deadlock-Guarded `const`）”。

use std::fmt;

use crate::security_council::P5;

/// 拟议的联合国宪章修正案。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProposedAmendment {
    /// 史诗级不可能任务：取消五常一票否决权。
    AbolishP5Veto,
    /// 扩充安理会常任理事国（“入常”经典大乱斗）。
    ExpandPermanentSeats { candidates: Vec<String> },
    /// 删除1945年遗留的“敌国条款”（第53条 & 第107条）。
    Delete1945EnemyStatesClause,
    /// 把托管理事会空大厅改造成联合国咖啡厅。
    TurnTrusteeshipHallIntoCafe,
    /// 正式将《联合国宪章》官方参考实现迁移至 Rust 2024 Edition！
    RewriteCharterInRust,
}

impl fmt::Display for ProposedAmendment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AbolishP5Veto => write!(f, "取消五大常任理事国一票否决权"),
            Self::ExpandPermanentSeats { candidates } => {
                write!(f, "安理会扩常提案（候选国：{}）", candidates.join("、"))
            }
            Self::Delete1945EnemyStatesClause => write!(f, "删除1945年遗留敌国条款（第53/107条）"),
            Self::TurnTrusteeshipHallIntoCafe => write!(f, "将托管理事会大厅改建为星巴克联名咖啡厅"),
            Self::RewriteCharterInRust => write!(f, "将《联合国宪章》官方标准重写为内存安全的 Rust"),
        }
    }
}

/// 第108条修宪失败错误类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmendmentError {
    /// 联大阶段连三分之二赞成票都没过。
    FailedGeneralAssemblyTwoThirds { actual_percent: u8 },
    /// 经典的火鸡不会投票赞成感恩节错误：一个或多个五常拒绝批准！
    TurkeysDoNotVoteForThanksgiving {
        proposal: String,
        blocked_by: Vec<P5>,
    },
}

impl fmt::Display for AmendmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FailedGeneralAssemblyTwoThirds { actual_percent } => write!(
                f,
                "❌ [第108条失败] 联大赞成率仅 {actual_percent}%，未达到全体会员国 2/3（67%）门槛。"
            ),
            Self::TurkeysDoNotVoteForThanksgiving {
                proposal,
                blocked_by,
            } => {
                let blockers: Vec<&str> = blocked_by.iter().map(|p| p.name_zh()).collect();
                write!(
                    f,
                    "🦃 [第108条 Catch-22 死锁！] 修正案《{proposal}》遭以下常任理事国拒绝批准：{}。\n   系统提示：指望五常投票削弱自己的特权，就像指望火鸡投票支持感恩节一样不现实！",
                    blockers.join("、")
                )
            }
        }
    }
}

impl std::error::Error for AmendmentError {}

/// 执行第108条宪章修正程序。
pub fn attempt_article_108_amendment(
    proposal: ProposedAmendment,
    ga_approval_percent: u8,
    p5_ratifications: [(P5, bool); 5],
) -> Result<String, AmendmentError> {
    if ga_approval_percent < 67 {
        return Err(AmendmentError::FailedGeneralAssemblyTwoThirds {
            actual_percent: ga_approval_percent,
        });
    }

    let blocked_by: Vec<P5> = p5_ratifications
        .into_iter()
        .filter_map(|(p5, ratified)| if !ratified { Some(p5) } else { None })
        .collect();

    if !blocked_by.is_empty() {
        return Err(AmendmentError::TurkeysDoNotVoteForThanksgiving {
            proposal: proposal.to_string(),
            blocked_by,
        });
    }

    Ok(format!(
        "🎉 [史诗级奇迹！第108条通过] 修正案《{proposal}》竟然获得了联大 {ga_approval_percent}% 赞成且五常全票批准！请检查是不是进入了平行宇宙！"
    ))
}

/// 第十七章（第53条 & 第107条）：“敌国条款”1945年遗留技术债状态查询。
pub fn enemy_states_clause_status() -> &'static str {
    #[cfg(feature = "legacy_1945_enemy_states_clause")]
    {
        "⚠️ [Feature Flag 已开启: legacy_1945_enemy_states_clause] 1945年二战敌国条款处于激活状态！（请尽快关闭此远古技术债开关）"
    }
    #[cfg(not(feature = "legacy_1945_enemy_states_clause"))]
    {
        "🏛️ [第53/107条技术债状态] 联大1995年第50/52号决议早已宣布其‘过时’，但为了避免第108条修宪引发大乱斗，目前仅通过默认关闭 Cargo feature flag 假装它不存在。"
    }
}
