//! # 《外层空间条约》(Outer Space Treaty, 1967) & 《月球协定》(1979)
//!
//! 太空法（Space Law）的宪法！也是专门用来粉碎“29.99 美元网购月球地契”骗局的终极法律武器：
//! - **第2条（不得据为己有原则）**：外层空间包括月球和其他天体，不得通过主权要求、使用或占领据为己有。
//! - **第4条（太空无核化）**：严禁在绕地球轨道放置核武器或任何其他类型大规模杀伤性武器。
//! - **第5条（宇航员是全人类的使节）**：无论国籍，遇险必须全力营救并安全送还发射国。
//! - **第7条 & 1972《空间物体所造成损害的国际责任公约》**：火箭残骸砸中别国牛棚？发射国承担**绝对赔偿责任**！

use std::fmt;

/// 天体类型（不可被任何国家或个人独占所有权）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CelestialBody {
    Moon,
    Mars,
    Europa,
    Asteroid(String),
}

impl fmt::Display for CelestialBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Moon => write!(f, "月球 (The Moon)"),
            Self::Mars => write!(f, "火星 (Mars)"),
            Self::Europa => write!(f, "木卫二 (Europa)"),
            Self::Asteroid(id) => write!(f, "小行星 {id}"),
        }
    }
}

/// 轨道载荷类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrbitalPayload {
    WeatherSatellite,
    SpaceTelescope,
    SpaceEspressoMachine,
    NuclearWeapon,
    OrbitalDeathRayWmd,
}

/// 太空法违规错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpaceLawError {
    /// 1967《外层空间条约》第2条：天体不得据为己有！
    ArticleIINonAppropriation { claimant: String, body: CelestialBody },
    /// 1967《外层空间条约》第4条：严禁在轨道部署大规模杀伤性武器！
    ArticleIVNoWmdInOrbit { launcher: String, payload: OrbitalPayload },
}

impl fmt::Display for SpaceLawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArticleIINonAppropriation { claimant, body } => write!(
                f,
                "🌕 [外层空间条约 第2条] 驳回 [{claimant}] 对 [{body}] 的主权/房产证申请！外层空间及一切天体不得通过主权要求、插旗或29.99美元网购地契据为己有！"
            ),
            Self::ArticleIVNoWmdInOrbit { launcher, payload } => write!(
                f,
                "☢️ [外层空间条约 第4条] 发射中止！[{launcher}] 试图将 {:?} 送入绕地轨道，严重违反外空无核化与禁止大规模杀伤性武器条款！",
                payload
            ),
        }
    }
}

impl std::error::Error for SpaceLawError {}

/// 尝试宣称对某个天体拥有主权或私有地契 —— 永远返回 `Err`！
pub fn claim_celestial_sovereignty(
    claimant: &str,
    body: CelestialBody,
) -> Result<(), SpaceLawError> {
    Err(SpaceLawError::ArticleIINonAppropriation {
        claimant: claimant.to_string(),
        body,
    })
}

/// 第4条：发射前轨道载荷合规审查。
pub fn authorize_orbital_launch(
    launcher: &str,
    payload: OrbitalPayload,
) -> Result<String, SpaceLawError> {
    match payload {
        OrbitalPayload::NuclearWeapon | OrbitalPayload::OrbitalDeathRayWmd => {
            Err(SpaceLawError::ArticleIVNoWmdInOrbit {
                launcher: launcher.to_string(),
                payload,
            })
        }
        other => Ok(format!(
            "🚀 [外层空间条约 第4条合规] {launcher} 发射的 {:?} 已通过和平利用外空审查，准予点火升空！",
            other
        )),
    }
}

/// 1972《空间责任公约》第2条：卫星/火箭残骸砸中地面物体时的绝对赔偿账单。
pub fn calculate_space_debris_liability(
    launching_state: &str,
    victim_state: &str,
    damaged_property: &str,
    usd_bill: u64,
) -> String {
    format!(
        "☄️ [1972空间责任公约 第2条绝对责任] {launching_state} 的太空残骸砸中了 {victim_state} 的「{damaged_property}」！无论是否存在过错，{launching_state} 必须全额赔付 ${usd_bill}（无免责抗辩）！"
    )
}

/// 1979《月球协定》(Moon Agreement) — 太空法界的著名冷板凳。
#[deprecated(
    since = "1979.12.18",
    note = "仅约17国批准，主要载人航天大国（中美俄等）均未参加，存在感远不如1967外层空间条约。"
)]
pub fn check_1979_moon_agreement_ratifiers() -> &'static str {
    "🌑 [1979《月球协定》] 虽然宣告月球为人类共同继承财产，但因为航天大国全都没签，至今仍在太空法冷板凳上坐着。"
}
