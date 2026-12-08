//! # 第一章 & 第二章：宗旨、原则与会员国 (Chapters I & II)
//!
//! 本模块使用 Rust 的所有权、借用检查器、私有字段和不可伪造的权限证明令牌（Capability Token），
//! 在**编译期**强制执行《联合国宪章》最核心的国际法原则：
//!
//! - **第2条第1项（主权平等）**：无论 GDP 是 `u8` 还是 `u128`，所有国家共享同一个 `SovereignState` 结构体。
//! - **第2条第4项（禁止使用武力与领土完整）**：领土 `Territory` 受 Rust 借用检查器保护，两个国家无法同时持有 `&mut Territory`；
//!   发动合法武力必须持有不可伪造证明令牌 `PeacekeepingMandate` 或 `SelfDefenseToken`。
//! - **第2条第7项（不干涉内政）**：内政数据存放在私有字段 `domestic_affairs` 中，外部 crate 在编译期无法直接读写！
//! - **第19条（欠费停权）**：拖欠会费满两年且无不可抗力者，联大投票权将被自动冻结。

use std::fmt;

/// 联合国经典外交表态分级表（从“礼貌围观”到“成立委员会研究要不要成立委员会”）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConcernLevel {
    /// 0级：微微挑眉
    MildlyNoticing,
    /// 1级：表示遗憾
    Regretful,
    /// 2级：表示关切
    Concerned,
    /// 3级：深切关切（经典永流传）
    DeeplyConcerned,
    /// 4级：严重关切（加粗字体版）
    GravelyConcerned,
    /// 5级：强烈谴责（措辞严厉到打印机冒烟）
    StronglyCondemning,
    /// 6级：连夜起草一封非常愤怒的抗议信
    WritingAVeryAngryLetter,
    /// 7级（终极形态）：成立特别工作组，专门研究是否需要成立一个委员会来评估成立委员会的可行性
    FormingACommitteeToStudyFormingACommittee,
}

impl ConcernLevel {
    /// 将外交关切等级提升一级（饱和递增，最高达到“成立委员会研究成立委员会”）。
    pub fn escalate(self) -> Self {
        match self {
            Self::MildlyNoticing => Self::Regretful,
            Self::Regretful => Self::Concerned,
            Self::Concerned => Self::DeeplyConcerned,
            Self::DeeplyConcerned => Self::GravelyConcerned,
            Self::GravelyConcerned => Self::StronglyCondemning,
            Self::StronglyCondemning => Self::WritingAVeryAngryLetter,
            Self::WritingAVeryAngryLetter => Self::FormingACommitteeToStudyFormingACommittee,
            Self::FormingACommitteeToStudyFormingACommittee => {
                Self::FormingACommitteeToStudyFormingACommittee
            }
        }
    }

    /// 输出标准联合国新闻发言人通稿。
    pub fn official_statement(self) -> &'static str {
        match self {
            Self::MildlyNoticing => "我们注意到了有关报道。",
            Self::Regretful => "我们对事态发展表示遗憾。",
            Self::Concerned => "我们对此表示关切，呼吁各方保持克制。",
            Self::DeeplyConcerned => "我们对此表示「深切关切」(Deeply Concerned™)！",
            Self::GravelyConcerned => "我们对此表示「严重关切」，并已将字体调大了两号！",
            Self::StronglyCondemning => "我们以最强烈的措辞予以谴责！（注：仍无强制执行力）",
            Self::WritingAVeryAngryLetter => "我们正在六种正式语言中挑选最愤怒的形容词起草公开信！",
            Self::FormingACommitteeToStudyFormingACommittee => {
                "我们决定成立一个跨部门特设工作组，以评估在明年春季成立一个研究委员会的必要性。"
            }
        }
    }
}

impl fmt::Display for ConcernLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} — {}", self, self.official_statement())
    }
}

/// 受 Rust 借用检查器保护的领土（第2条第4项：领土完整）。
///
/// 根据 Rust 的别名规则（Aliasing XOR Mutability）：
/// - 多个国家可以同时持有 `&Territory`（和平外交访问、旅游、卫星观测）。
/// - 同一时刻只能有一个主体持有 `&mut Territory`（排他性主权管辖）。
/// - 任何试图制造双份 `&mut Territory` 的侵略行为，都会直接被 `rustc`（E0499）当场击毙！
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Territory {
    pub name: String,
    pub area_sq_km: u64,
    sovereign_owner: String,
    pub demilitarized: bool,
}

impl Territory {
    pub fn new(name: impl Into<String>, area_sq_km: u64, owner: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            area_sq_km,
            sovereign_owner: owner.into(),
            demilitarized: false,
        }
    }

    /// 只读外交访问（共享不可变借用 `&self`，允许任意多个国家并发访问）。
    pub fn diplomatic_visit(&self, visitor: &str) -> String {
        format!(
            "🕊️ [{visitor}] 对 [{}]（主权归属：{}）进行了和平友好访问（共享引用 &Territory）。",
            self.name, self.sovereign_owner
        )
    }

    /// 行使排他性领土主权（需要 `&mut self`，借用检查器确保同一时间只有一个合法主权者）。
    pub fn exercise_sovereignty(&mut self, action: &str) -> String {
        format!(
            "🏛️ [{}] 在领土 [{}] 上合法行使排他性主权：{action}",
            self.sovereign_owner, self.name
        )
    }

    pub fn owner(&self) -> &str {
        &self.sovereign_owner
    }
}

/// 第2条第7项：本质上属于任何国家国内管辖之事件。
///
/// 注意：所有字段均为严格私有！联合国宪章绝不授权外部代码直接读取或篡改这些字段。
#[derive(Debug, Clone)]
struct DomesticAffairs {
    secret_tax_rate: f64,
    national_wifi_password: String,
}

impl DomesticAffairs {
    fn new(name: &str) -> Self {
        Self {
            secret_tax_rate: 0.25,
            national_wifi_password: format!("{name}_sovereign_1945!"),
        }
    }
}

/// 第二章（第3-6条）：会员国资格状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MembershipStatus {
    /// 第3条：1945年创始会员国（老牌 OG）。
    FoundingMember1945,
    /// 第4条：经安理会推荐、大会决议接纳的会员国。
    AdmittedMember,
    /// 常驻观察员（可以坐在会场里发言，但没有投票按钮）。
    PermanentObserver,
    /// 第5条：被暂停会员权利及特权。
    SuspendedArticle5,
    /// 第6条：屡次违反宪章原则而被除名（历史上从未真正触发过的隐藏成就）。
    ExpelledArticle6,
}

/// 不可伪造证明令牌（Capability Token）：安理会第七章维和武力授权。
///
/// 具有私有字段 `_private: ()`，外部代码**绝对无法伪造构造**，
/// **只能**由 [`crate::security_council`] 模块在合法通过第七章决议后签发！
#[derive(Debug)]
pub struct PeacekeepingMandate {
    pub(crate) resolution_id: String,
    _private: (),
}

impl PeacekeepingMandate {
    pub(crate) fn issue(resolution_id: impl Into<String>) -> Self {
        Self {
            resolution_id: resolution_id.into(),
            _private: (),
        }
    }

    pub fn resolution_id(&self) -> &str {
        &self.resolution_id
    }
}

/// 第51条：自然自卫权令牌。
///
/// 会员国受武力攻击时，在安理会采取必要办法以前，本宪章不得认为禁止行使单独或集体自卫之自然权利。
#[derive(Debug, Clone)]
pub struct SelfDefenseToken {
    pub defender: String,
    pub attacker: String,
    pub reported_to_security_council: bool,
    _private: (),
}

impl SelfDefenseToken {
    pub(crate) fn new(defender: impl Into<String>, attacker: impl Into<String>) -> Self {
        Self {
            defender: defender.into(),
            attacker: attacker.into(),
            reported_to_security_council: true,
            _private: (),
        }
    }
}

/// 违反第2条第4项或第2条第7项时的错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SovereigntyError {
    /// 第2条第4项：未获授权禁止使用武力。
    Article2Paragraph4Violation { aggressor: String, target: String },
    /// 第2条第7项：干涉内政（试图越权访问私有字段）。
    Article2Paragraph7DomesticInterference { target: String },
    /// 第19条：拖欠会费达到或超过两年，丧失联大投票权！
    Article19ArrearsSuspension {
        state: String,
        years_overdue: u8,
    },
    /// 非正式会员国（如观察员、被停权或被除名国家）无权投票。
    NotEligibleToVote {
        state: String,
        status: MembershipStatus,
    },
}

impl fmt::Display for SovereigntyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Article2Paragraph4Violation { aggressor, target } => write!(
                f,
                "🚨 [第2条第4项违宪] [{aggressor}] 试图在未持有 PeacekeepingMandate 或 SelfDefenseToken 的情况下对 [{target}] 使用武力！已被宪章编译器拦截。"
            ),
            Self::Article2Paragraph7DomesticInterference { target } => write!(
                f,
                "🔒 [第2条第7项保护] 拒绝访问 [{target}] 的私有字段 domestic_affairs：联合国不得干涉本质上属于国内管辖之事件！"
            ),
            Self::Article19ArrearsSuspension {
                state,
                years_overdue,
            } => write!(
                f,
                "💸 [第19条欠费停权] [{state}] 已拖欠联合国会费 {years_overdue} 年（>=2年）且无不可抗力证明，联大投票按钮已自动锁定！请先扫码补缴会费。"
            ),
            Self::NotEligibleToVote { state, status } => write!(
                f,
                "🚫 [{state}] 当前会员状态为 {:?}，无权在联合国大会投票。",
                status
            ),
        }
    }
}

impl std::error::Error for SovereigntyError {}

/// 主权国家结构体（第2条第1项：主权平等原则）。
#[derive(Debug, Clone)]
pub struct SovereignState {
    pub name: String,
    pub iso_code: String,
    pub status: MembershipStatus,
    /// 拖欠会费年数（>= 2 将触发第19条停权）。
    pub dues_arrears_years: u8,
    /// 是否存在大会认可的“非本国所能控制之情形”（第19条但书）。
    pub force_majeure_excuse: bool,
    /// 受借用检查器保护的领土。
    pub territory: Territory,
    /// 当前外交关切等级。
    pub concern_level: ConcernLevel,
    /// 第2条第7项：严格私有的内政字段，外部不可见。
    #[allow(dead_code)]
    domestic_affairs: DomesticAffairs,
}

impl SovereignState {
    /// 创建一个新的主权国家。
    pub fn new(
        name: impl Into<String>,
        iso_code: impl Into<String>,
        status: MembershipStatus,
        area_sq_km: u64,
    ) -> Self {
        let name = name.into();
        let territory = Territory::new(format!("{name}本土"), area_sq_km, name.clone());
        let domestic_affairs = DomesticAffairs::new(&name);
        Self {
            name,
            iso_code: iso_code.into(),
            status,
            dues_arrears_years: 0,
            force_majeure_excuse: false,
            territory,
            concern_level: ConcernLevel::MildlyNoticing,
            domestic_affairs,
        }
    }

    /// 检查该国在联大是否拥有合法投票权（检查第4-6条状态与第19条会费状态）。
    pub fn check_ga_voting_eligibility(&self) -> Result<(), SovereigntyError> {
        match self.status {
            MembershipStatus::FoundingMember1945 | MembershipStatus::AdmittedMember => {}
            other => {
                return Err(SovereigntyError::NotEligibleToVote {
                    state: self.name.clone(),
                    status: other,
                });
            }
        }

        if self.dues_arrears_years >= 2 && !self.force_majeure_excuse {
            return Err(SovereigntyError::Article19ArrearsSuspension {
                state: self.name.clone(),
                years_overdue: self.dues_arrears_years,
            });
        }

        Ok(())
    }

    /// 升级外交表态等级。
    pub fn escalate_concern(&mut self) -> ConcernLevel {
        self.concern_level = self.concern_level.escalate();
        self.concern_level
    }

    /// 尝试单方面非法干涉他国领土或内政 —— 永远返回 `Err`！
    pub fn attempt_unilateral_invasion(&self, target: &SovereignState) -> Result<(), SovereigntyError> {
        Err(SovereigntyError::Article2Paragraph4Violation {
            aggressor: self.name.clone(),
            target: target.name.clone(),
        })
    }

    /// 尝试偷看他国私有内政（第2条第7项拦截）。
    pub fn inspect_foreign_domestic_affairs(
        &self,
        target: &SovereignState,
    ) -> Result<String, SovereigntyError> {
        if self.iso_code == target.iso_code {
            return Ok(format!(
                "本国内政自查：税率 {:.0}%，国家WiFi密码长度 {} 位。",
                self.domestic_affairs.secret_tax_rate * 100.0,
                self.domestic_affairs.national_wifi_password.len()
            ));
        }
        Err(SovereigntyError::Article2Paragraph7DomesticInterference {
            target: target.name.clone(),
        })
    }

    /// 持有合法的第七章 `PeacekeepingMandate` 令牌，派遣蓝盔维和部队。
    pub fn deploy_blue_helmets(&self, mandate: &PeacekeepingMandate, region: &str) -> String {
        format!(
            "🪖 [蓝盔出动] {} 依据安理会第七章授权决议 [{}] 向 {} 派遣维和部队（已通过类型检查，合法使用武力）！",
            self.name,
            mandate.resolution_id(),
            region
        )
    }

    /// 持有第51条 `SelfDefenseToken` 令牌，行使合法自卫权。
    pub fn exercise_article_51_defense(&self, token: &SelfDefenseToken) -> String {
        format!(
            "🛡️ [第51条自卫] {} 针对 {} 的武力攻击行使合法自卫权（已向安理会提交书面报告：{}）。",
            token.defender, token.attacker, token.reported_to_security_council
        )
    }
}
