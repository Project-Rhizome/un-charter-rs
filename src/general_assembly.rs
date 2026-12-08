//! # 第四章：联合国大会 (Chapter IV — The General Assembly, Articles 9–22)
//!
//! - **第18条第1项**：大会之每一会员国，应有一个投票权（不管你是超级大国还是袖珍岛国，人人一票）。
//! - **第18条第2项**：重要问题（和平与安全、选举、预算、接纳/除名会员国）需到会及投票之会员国 **三分之二多数** 决定。
//! - **第18条第3项**：其他一般问题以到会及投票之会员国 **过半数** 决定。
//! - **第19条**：欠缴会费达到或超过两年者，自动剥夺投票权。
//! - **零成本抽象彩蛋**：联大决议返回 `NonBindingResolution`，其 `.enforce()` 方法具有真正的**零运行时开销**——因为它什么也不会强制执行！

use std::collections::HashMap;
use std::fmt;

use crate::sovereignty::{SovereignState, SovereigntyError};

/// 联大投票选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GaVote {
    /// 赞成
    Yes,
    /// 反对
    No,
    /// 弃权（根据联大议事规则第86条，“到会及投票”仅计算赞成与反对，弃权不计入分母！）
    Abstain,
    /// 没来开会（去纽约曼哈顿喝咖啡了）
    AbsentForCoffee,
}

/// 第18条：联大表决事项分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionType {
    /// 第18条第3项：一般问题（简单多数 > 50%）。
    Ordinary,
    /// 第18条第2项：重要问题（三分之二多数 >= 66.67%）。
    Important,
}

impl fmt::Display for QuestionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ordinary => write!(f, "一般问题（第18条第3项：简单多数 > 50%）"),
            Self::Important => write!(f, "重要问题（第18条第2项：三分之二多数 >= 2/3）"),
        }
    }
}

/// 联大决议的“强制执行”报告（零成本道义力量）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnforcementReport {
    pub resolution_number: String,
    /// 实际硬性物理强制力（恒定为 0）。
    pub actual_enforcement_power: u8,
    /// 生成的精美六语 PDF 文件份数。
    pub pdf_copies_printed: usize,
    pub moral_authority_message: String,
}

/// 联合国大会通过的决议（第10-14条：建议性质，不具法律约束力）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonBindingResolution {
    pub number: String,
    pub title: String,
    pub question_type: QuestionType,
    pub yes_votes: usize,
    pub no_votes: usize,
    pub abstentions: usize,
    pub absentees: usize,
    /// 因第19条欠费或非正式会员国身份被拦截的投票者。
    pub disqualified_voters: Vec<(String, SovereigntyError)>,
}

impl NonBindingResolution {
    /// 尝试“强制执行”一项联大决议。
    ///
    /// 这是一个经典的 Rust **零成本抽象（Zero-Cost Abstraction）**：
    /// 它不会派遣一兵一卒，不会冻结一分资产，只在控制台输出崇高的道义光辉，并打印 6 份 PDF。
    #[inline(always)]
    pub fn enforce(&self) -> EnforcementReport {
        EnforcementReport {
            resolution_number: self.number.clone(),
            actual_enforcement_power: 0,
            pdf_copies_printed: crate::preamble::OFFICIAL_LANGUAGES_COUNT,
            moral_authority_message: format!(
                "📜 联大决议 [{}]《{}》已成功执行！(注：本决议具有无与伦比的道义力量，运行时开销 = 0ns，物理强制力 = 0)",
                self.number, self.title
            ),
        }
    }
}

/// 联大表决失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GaVoteError {
    /// 无人投赞成或反对票（全部弃权或喝咖啡去了）。
    NoValidVotesCast,
    /// 未达到法定通过比例。
    FailedToPass {
        title: String,
        question_type: QuestionType,
        yes_votes: usize,
        no_votes: usize,
        abstentions: usize,
        disqualified_voters: Vec<(String, SovereigntyError)>,
    },
}

impl fmt::Display for GaVoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoValidVotesCast => write!(f, "😴 无人投出有效赞成/反对票：全场都在弃权或喝咖啡。"),
            Self::FailedToPass {
                title,
                question_type,
                yes_votes,
                no_votes,
                abstentions,
                ..
            } => write!(
                f,
                "❌ 联大提案《{title}》未获通过！（规则：{question_type}；赞成 {yes_votes} / 反对 {no_votes} / 弃权 {abstentions}）"
            ),
        }
    }
}

impl std::error::Error for GaVoteError {}

/// 联合国大会结构体。
#[derive(Debug, Clone)]
pub struct GeneralAssembly {
    /// 当前届次（例如第 81 届联大）。
    pub session: u32,
    pub members: Vec<SovereignState>,
    pub resolutions_passed: Vec<NonBindingResolution>,
}

impl GeneralAssembly {
    pub fn new(session: u32, members: Vec<SovereignState>) -> Self {
        Self {
            session,
            members,
            resolutions_passed: Vec::new(),
        }
    }

    /// 就一项提案举行表决（严格遵循第18条、第19条及议事规则第86条）。
    pub fn vote(
        &mut self,
        title: impl Into<String>,
        question_type: QuestionType,
        ballots: &[(&str, GaVote)],
    ) -> Result<NonBindingResolution, GaVoteError> {
        let title = title.into();
        let ballot_map: HashMap<&str, GaVote> = ballots.iter().copied().collect();

        let mut yes_votes = 0usize;
        let mut no_votes = 0usize;
        let mut abstentions = 0usize;
        let mut absentees = 0usize;
        let mut disqualified_voters = Vec::new();

        for member in &self.members {
            let vote = ballot_map
                .get(member.iso_code.as_str())
                .or_else(|| ballot_map.get(member.name.as_str()))
                .copied()
                .unwrap_or(GaVote::AbsentForCoffee);

            if vote == GaVote::AbsentForCoffee {
                absentees += 1;
                continue;
            }

            // 第19条及会员资格检查
            if let Err(err) = member.check_ga_voting_eligibility() {
                disqualified_voters.push((member.name.clone(), err));
                continue;
            }

            match vote {
                GaVote::Yes => yes_votes += 1,
                GaVote::No => no_votes += 1,
                GaVote::Abstain => abstentions += 1,
                GaVote::AbsentForCoffee => absentees += 1,
            }
        }

        let present_and_voting = yes_votes + no_votes;
        if present_and_voting == 0 {
            return Err(GaVoteError::NoValidVotesCast);
        }

        // 用整数运算避免浮点误差：
        // - 一般问题：yes * 2 > total
        // - 重要问题：yes * 3 >= total * 2
        let passed = match question_type {
            QuestionType::Ordinary => yes_votes * 2 > present_and_voting,
            QuestionType::Important => yes_votes * 3 >= present_and_voting * 2,
        };

        if !passed {
            return Err(GaVoteError::FailedToPass {
                title,
                question_type,
                yes_votes,
                no_votes,
                abstentions,
                disqualified_voters,
            });
        }

        let res_num = format!("A/RES/{}/{}", self.session, self.resolutions_passed.len() + 1);
        let resolution = NonBindingResolution {
            number: res_num,
            title,
            question_type,
            yes_votes,
            no_votes,
            abstentions,
            absentees,
            disqualified_voters,
        };

        self.resolutions_passed.push(resolution.clone());
        Ok(resolution)
    }
}
