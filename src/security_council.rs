//! # 第五、六、七章：安全理事会、和平解决争端与强制行动 (Chapters V, VI & VII)
//!
//! 欢迎来到联合国唯一真正拥有硬核运行时权限的内核模块！
//!
//! - **第23条**：安理会由 15 个理事国组成（5个常任理事国 P5 + 10个任期2年的非常任理事国）。
//! - **第27条第2项（程序事项）**：9票赞成即通过，**不可行使否决权**。
//! - **第27条第3项（实质事项）**：9票赞成 + 全体常任理事国不投反对票。
//!   > 注：宪章原文写的是“包括全体常任理事国之同意票”，但在 1946 年后的国际法实践中，
//!   > 常任理事国**弃权不构成否决**。这就是国际法界的 **Hyrum's Law**（把历史未定义行为写进了事实规范）！
//! - **第七章（第39-51条）**：使用 Rust **Typestate（类型状态机）** 保证升级步骤严谨有序：
//!   `ThreatDetermined (第39条)` -> `SanctionsActive (第41条)` -> `ForceAuthorized (第42条，签发蓝盔令牌)`。

use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;

use crate::sovereignty::{PeacekeepingMandate, SelfDefenseToken};

/// 五大常任理事国 (P5 — Permanent Five, Article 23)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum P5 {
    China,
    France,
    Russia,
    UnitedKingdom,
    UnitedStates,
}

impl P5 {
    pub const ALL: [P5; 5] = [
        P5::China,
        P5::France,
        P5::Russia,
        P5::UnitedKingdom,
        P5::UnitedStates,
    ];

    pub fn name_zh(self) -> &'static str {
        match self {
            Self::China => "中国 (CN)",
            Self::France => "法国 (FR)",
            Self::Russia => "俄罗斯 (RU)",
            Self::UnitedKingdom => "英国 (UK)",
            Self::UnitedStates => "美国 (US)",
        }
    }

    pub fn iso_code(self) -> &'static str {
        match self {
            Self::China => "CN",
            Self::France => "FR",
            Self::Russia => "RU",
            Self::UnitedKingdom => "GB",
            Self::UnitedStates => "US",
        }
    }

    /// 五常按下否决键时的经典外交辞令。
    pub fn classic_veto_excuse(self) -> &'static str {
        match self {
            Self::China => "该草案未能充分反映各方关切，不利于推动政治解决，且未充分协商。",
            Self::France => "Nous devons défendre la souveraineté et la tradition diplomatique européenne.",
            Self::Russia => "该草案存在明显的单边偏见，试图干涉主权事务，我们不得不动用否决权。",
            Self::UnitedKingdom => "With the greatest respect to the Council, this draft is regrettably unbalanced.",
            Self::UnitedStates => "该草案未能平衡核心安全关切，恐将破坏正在进行的外交斡旋努力。",
        }
    }
}

impl fmt::Display for P5 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name_zh())
    }
}

/// # Safety
///
/// 实现此 `unsafe trait` 必须满足以下 1945 年全局不变量：
/// 1. 在第二次世界大战中站在反法西斯同盟胜利一方。
/// 2. 拥有核威慑或 1945 年旧金山会议的祖传 root 权限。
///
/// 试图在运行时篡改此 trait 的实现列表将导致地缘政治未定义行为（Geopolitical UB）。
pub unsafe trait PermanentFivePrivilege {
    fn seat(&self) -> P5;
    fn has_one_vote_veto(&self) -> bool {
        true
    }
}

// SAFETY: P5 枚举的所有变体均为 1945 年《联合国宪章》第23条硬编码的常任理事国。
unsafe impl PermanentFivePrivilege for P5 {
    fn seat(&self) -> P5 {
        *self
    }
}

/// 安理会理事国席位（5常任 + 10非常任）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CouncilSeat {
    Permanent(P5),
    NonPermanent {
        name: String,
        iso_code: String,
        term_years_left: u8,
    },
}

impl CouncilSeat {
    pub fn code(&self) -> &str {
        match self {
            Self::Permanent(p5) => p5.iso_code(),
            Self::NonPermanent { iso_code, .. } => iso_code.as_str(),
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            Self::Permanent(p5) => format!("★ {}", p5.name_zh()),
            Self::NonPermanent { name, iso_code, .. } => format!("{name} ({iso_code})"),
        }
    }
}

/// 安理会投票选项。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CouncilVote {
    Yes,
    No,
    Abstain,
    /// 一票否决（仅常任理事国在实质事项中生效；非常任理事国按下去只会有“咔哒”音效）。
    Veto(String),
}

/// 第27条：表决事项性质。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatterKind {
    /// 第27条第2项：程序事项（9票赞成即通过，免疫五常否决权！）。
    Procedural,
    /// 第27条第3项：实质事项（9票赞成 + 五常零反对/零否决；五常弃权不算否决！）。
    Substantive,
}

/// 决议的宪章依据。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChapterBasis {
    /// 第六章：和平解决争端（建议性质）。
    ChapterVI,
    /// 第七章：对和平之威胁、和平之破坏及侵略行为之应付办法（具有强制约束力！）。
    ChapterVII,
}

/// 安理会表决错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityCouncilError {
    /// 第23条错误：安理会必须正好有 15 个理事国。
    InvalidCouncilSize { expected: usize, actual: usize },
    /// 著名的“一票否决”短路错误！
    Vetoed {
        by: P5,
        reason: String,
        yes_votes: usize,
        no_votes: usize,
        abstentions: usize,
    },
    /// 票数不足 9 票。
    InsufficientVotes {
        yes_votes: usize,
        required: usize,
        no_votes: usize,
        abstentions: usize,
    },
}

impl fmt::Display for SecurityCouncilError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCouncilSize { expected, actual } => {
                write!(f, "第23条错误：安理会应为 {expected} 国，当前为 {actual} 国。")
            }
            Self::Vetoed {
                by,
                reason,
                yes_votes,
                no_votes,
                abstentions,
            } => write!(
                f,
                "🔨 [一票否决！VETOED!] 尽管获得 {yes_votes} 票赞成（反对 {no_votes}，弃权 {abstentions}），但常任理事国 [{by}] 拍下了红色否决按钮！理由：「{reason}」"
            ),
            Self::InsufficientVotes {
                yes_votes,
                required,
                no_votes,
                abstentions,
            } => write!(
                f,
                "❌ 草案未获通过：仅获 {yes_votes} 票赞成（至少需要 {required} 票；反对 {no_votes}，弃权 {abstentions}）。"
            ),
        }
    }
}

impl std::error::Error for SecurityCouncilError {}

/// 安理会通过的正式决议（第25条：全体会员国同意依宪章接受并履行安理会之决议）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingResolution {
    pub number: String,
    pub title: String,
    pub matter_kind: MatterKind,
    pub chapter: ChapterBasis,
    pub yes_votes: usize,
    pub no_votes: usize,
    pub abstentions: usize,
    /// 记录那些“弃权但按1946惯例不构成否决”的五常成员。
    pub p5_abstentions_via_hyrums_law: Vec<P5>,
    /// 记录那些试图按否决键但被系统嘲笑的非常任理事国。
    pub fake_veto_attempts: Vec<String>,
}

impl BindingResolution {
    /// 只有依据第七章通过的实质决议，才能签发不可伪造的权限令牌 `PeacekeepingMandate`！
    pub fn issue_peacekeeping_mandate(&self) -> Option<PeacekeepingMandate> {
        if self.chapter == ChapterBasis::ChapterVII && self.matter_kind == MatterKind::Substantive {
            Some(PeacekeepingMandate::issue(self.number.clone()))
        } else {
            None
        }
    }
}

/// 安全理事会引擎。
#[derive(Debug, Clone)]
pub struct SecurityCouncil {
    pub seats: Vec<CouncilSeat>,
    pub resolution_counter: u32,
    pub vetoes_cast_total: u32,
}

impl SecurityCouncil {
    /// 构建标准 15 国安理会（5常任 + 10非常任）。
    pub fn standard_15_members() -> Self {
        let mut seats = Vec::with_capacity(15);
        for p5 in P5::ALL {
            seats.push(CouncilSeat::Permanent(p5));
        }
        let non_permanents = [
            ("阿尔及利亚", "DZ"),
            ("丹麦", "DK"),
            ("希腊", "GR"),
            ("圭亚那", "GY"),
            ("巴基斯坦", "PK"),
            ("巴拿马", "PA"),
            ("韩国", "KR"),
            ("塞拉利昂", "SL"),
            ("斯洛文尼亚", "SI"),
            ("索马里", "SO"),
        ];
        for (name, code) in non_permanents {
            seats.push(CouncilSeat::NonPermanent {
                name: name.to_string(),
                iso_code: code.to_string(),
                term_years_left: 2,
            });
        }

        Self {
            seats,
            resolution_counter: 2800,
            vetoes_cast_total: 0,
        }
    }

    /// 举行安理会表决（完整实现第27条程序/实质分流、一票否决与1946年弃权惯例）。
    pub fn vote(
        &mut self,
        title: impl Into<String>,
        matter_kind: MatterKind,
        chapter: ChapterBasis,
        ballots: &[(&str, CouncilVote)],
    ) -> Result<BindingResolution, SecurityCouncilError> {
        if self.seats.len() != 15 {
            return Err(SecurityCouncilError::InvalidCouncilSize {
                expected: 15,
                actual: self.seats.len(),
            });
        }

        let title = title.into();
        let ballot_map: HashMap<&str, &CouncilVote> =
            ballots.iter().map(|(k, v)| (*k, v)).collect();

        let mut yes_votes = 0usize;
        let mut no_votes = 0usize;
        let mut abstentions = 0usize;
        let mut p5_abstentions_via_hyrums_law = Vec::new();
        let mut fake_veto_attempts = Vec::new();
        let mut veto_trigger: Option<(P5, String)> = None;

        for seat in &self.seats {
            let vote = ballot_map
                .get(seat.code())
                .copied()
                .cloned()
                .unwrap_or(CouncilVote::Abstain);

            match (seat, vote) {
                (_, CouncilVote::Yes) => yes_votes += 1,
                (CouncilSeat::Permanent(p5), CouncilVote::Abstain) => {
                    abstentions += 1;
                    // 1946 年国际法 Hyrum's Law：五常弃权不视为否决！
                    p5_abstentions_via_hyrums_law.push(*p5);
                }
                (CouncilSeat::NonPermanent { .. }, CouncilVote::Abstain) => {
                    abstentions += 1;
                }
                (CouncilSeat::Permanent(p5), CouncilVote::No) => {
                    no_votes += 1;
                    if matter_kind == MatterKind::Substantive && veto_trigger.is_none() {
                        veto_trigger = Some((*p5, p5.classic_veto_excuse().to_string()));
                    }
                }
                (CouncilSeat::Permanent(p5), CouncilVote::Veto(reason)) => {
                    no_votes += 1;
                    if matter_kind == MatterKind::Substantive && veto_trigger.is_none() {
                        let effective_reason = if reason.is_empty() {
                            p5.classic_veto_excuse().to_string()
                        } else {
                            reason
                        };
                        veto_trigger = Some((*p5, effective_reason));
                    }
                }
                (CouncilSeat::NonPermanent { .. }, CouncilVote::No) => {
                    no_votes += 1;
                }
                (CouncilSeat::NonPermanent { name, .. }, CouncilVote::Veto(_)) => {
                    no_votes += 1;
                    fake_veto_attempts.push(format!(
                        "{name} 试图拍下否决键，但系统提示：该按钮仅为装饰性贴纸，已降级为普通反对票。"
                    ));
                }
            }
        }

        // 第27条第3项：在实质事项中，若触发五常否决且票数统计完毕，直接一票否决！
        if let Some((by, reason)) = veto_trigger {
            self.vetoes_cast_total += 1;
            return Err(SecurityCouncilError::Vetoed {
                by,
                reason,
                yes_votes,
                no_votes,
                abstentions,
            });
        }

        // 第27条第2&3项：至少需要 9 票赞成
        if yes_votes < 9 {
            return Err(SecurityCouncilError::InsufficientVotes {
                yes_votes,
                required: 9,
                no_votes,
                abstentions,
            });
        }

        self.resolution_counter += 1;
        Ok(BindingResolution {
            number: format!("S/RES/{}", self.resolution_counter),
            title,
            matter_kind,
            chapter,
            yes_votes,
            no_votes,
            abstentions,
            p5_abstentions_via_hyrums_law,
            fake_veto_attempts,
        })
    }
}

// ============================================================================
// 第六章：和平解决争端 (Chapter VI, Article 33)
// ============================================================================

/// 第33条列举的和平解决争端方法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacificMethod {
    Negotiation,
    Enquiry,
    Mediation,
    Conciliation,
    Arbitration,
    JudicialSettlement,
    /// 21世纪热修复补丁（原1945文本未包含）
    PassiveAggressivePressRelease,
}

// ============================================================================
// 第七章：Typestate（类型状态机）强制升级管道 (Articles 39–42)
// ============================================================================

/// 第七章阶段标记：第39条（断定和平威胁存在）。
pub struct ThreatDetermined;
/// 第七章阶段标记：第41条（已实施非武力制裁）。
pub struct SanctionsActive;
/// 第七章阶段标记：第42条（已授权海陆空维和武力行动）。
pub struct ForceAuthorized;

/// 第41条：武力以外之办法（制裁选项）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SanctionKind {
    ArmsEmbargo,
    AssetFreeze,
    TravelBan,
    SeverDiplomaticRelations,
    /// 娱乐扩展条款：极具杀伤力的软实力制裁
    BanFromEurovisionAndWorldCup,
}

impl fmt::Display for SanctionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArmsEmbargo => write!(f, "武器禁运 (Arms Embargo)"),
            Self::AssetFreeze => write!(f, "资产冻结 (Asset Freeze)"),
            Self::TravelBan => write!(f, "旅行禁令 (Travel Ban)"),
            Self::SeverDiplomaticRelations => write!(f, "断绝外交关系"),
            Self::BanFromEurovisionAndWorldCup => write!(f, "禁止参加世界杯与欧歌赛（终极精神制裁）"),
        }
    }
}

/// 第七章类型状态机：强制要求必须先经过第39条断定、再经过第41条非武力措施评估，才能进入第42条武力授权！
pub struct ChapterVIIEscalation<Stage> {
    pub crisis_name: String,
    pub resolution_id: String,
    pub sanctions: Vec<SanctionKind>,
    _stage: PhantomData<Stage>,
}

impl ChapterVIIEscalation<ThreatDetermined> {
    /// 第39条：由安理会第七章决议启动危机定性。
    pub fn determine_threat(resolution: &BindingResolution) -> Option<Self> {
        if resolution.chapter != ChapterBasis::ChapterVII {
            return None;
        }
        Some(Self {
            crisis_name: resolution.title.clone(),
            resolution_id: resolution.number.clone(),
            sanctions: Vec::new(),
            _stage: PhantomData,
        })
    }

    /// 第41条：实施武力以外的制裁措施，状态机推进至 `SanctionsActive`。
    pub fn impose_article_41_sanctions(
        mut self,
        sanctions: Vec<SanctionKind>,
    ) -> ChapterVIIEscalation<SanctionsActive> {
        self.sanctions = sanctions;
        ChapterVIIEscalation {
            crisis_name: self.crisis_name,
            resolution_id: self.resolution_id,
            sanctions: self.sanctions,
            _stage: PhantomData,
        }
    }
}

impl ChapterVIIEscalation<SanctionsActive> {
    /// 第42条：认定第41条制裁不足以维持和平，正式授权采取必要武力并签发不可伪造的 `PeacekeepingMandate` 令牌！
    pub fn escalate_to_article_42_force(
        self,
    ) -> (ChapterVIIEscalation<ForceAuthorized>, PeacekeepingMandate) {
        let mandate = PeacekeepingMandate::issue(self.resolution_id.clone());
        let next = ChapterVIIEscalation {
            crisis_name: self.crisis_name,
            resolution_id: self.resolution_id,
            sanctions: self.sanctions,
            _stage: PhantomData,
        };
        (next, mandate)
    }
}

// ============================================================================
// 第43-47条：军事参谋团 (Military Staff Committee) — 1947年起的活化石
// ============================================================================

/// 第47条：军事参谋团（由五常参谋总长代表组成）。
///
/// 原本设计为指挥联合国常备军的“宇宙无敌总参谋部”，结果 1947 年冷战一来就彻底死锁。
/// 搞笑的历史事实：它至今仍然每两周开一次会，喝杯咖啡、确认一下今天没事干，5分钟后宣布休会！
#[deprecated(
    since = "1947.0.0",
    note = "因冷战死锁从未实际指挥过一兵一卒；现主要职能为每两周聚会喝咖啡并在5分钟内宣布休会。"
)]
#[derive(Debug, Clone)]
pub struct MilitaryStaffCommittee {
    pub biweekly_meetings_held: u32,
    pub troops_ever_commanded: u32,
}

#[allow(deprecated)]
impl MilitaryStaffCommittee {
    pub fn since_1947() -> Self {
        Self {
            biweekly_meetings_held: 2050,
            troops_ever_commanded: 0,
        }
    }

    pub fn hold_biweekly_meeting(&mut self) -> String {
        self.biweekly_meetings_held += 1;
        format!(
            "☕ [军事参谋团第 {} 次例会] 会议开始 -> 互相礼貌微笑 -> 确认无议程 -> 4分30秒后宣布休会！（累计指挥兵力：{} 人）",
            self.biweekly_meetings_held, self.troops_ever_commanded
        )
    }
}

/// 第51条：行使单独或集体自卫之自然权利。
pub fn invoke_article_51_self_defense(
    defender: impl Into<String>,
    attacker: impl Into<String>,
) -> SelfDefenseToken {
    SelfDefenseToken::new(defender, attacker)
}
