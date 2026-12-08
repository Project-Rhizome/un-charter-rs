//! # 《南极条约》(The Antarctic Treaty, 1959)
//!
//! 冷战高峰期美苏罕见握手签下的奇迹条约：把整个南极洲变成了全球最大的和平科研冰箱！
//! - **第1条**：南极只能用于和平目的，禁止任何军事基地、演习或武器试验。
//! - **第4条**：领土主权主张全部放进“法律冷冻柜 (`FrozenTerritorialClaim`)”——既不承认、也不否认、更不允许提出新主张！
//! - **第5条**：禁止核爆炸与放射性废料处置。

use std::fmt;

/// 南极拟开展的活动类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntarcticActivity {
    PenguinPopulationCensus,
    IceCoreClimateDrilling,
    AuroraPhotography,
    MilitaryBaseConstruction,
    NuclearWasteDisposal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AntarcticError {
    ArticleINoMilitaryActivity,
    ArticleVNoNuclearActivity,
    ArticleIVClaimsAreFrozen { claimant: String },
}

impl fmt::Display for AntarcticError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArticleINoMilitaryActivity => write!(
                f,
                "🐧 [南极条约 第1条] 严禁在南纬60度以南建设军事基地或进行军事演习！企鹅拒绝卷入军备竞赛！"
            ),
            Self::ArticleVNoNuclearActivity => write!(
                f,
                "☢️ [南极条约 第5条] 严禁在南极进行核爆炸或倾倒放射性废料！"
            ),
            Self::ArticleIVClaimsAreFrozen { claimant } => write!(
                f,
                "🧊 [南极条约 第4条法律冷冻柜] 拒绝 [{claimant}] 提出新的南极领土主张！条约有效期内一切领土主张均处于零下 60°C 冻结状态。"
            ),
        }
    }
}

impl std::error::Error for AntarcticError {}

/// 第4条：不可变冷冻箱，存放1959年前的历史领土主张（只读，不可增删改）。
#[derive(Debug, Clone)]
pub struct FrozenTerritorialClaim {
    pub claimant: String,
    pub sector_description: String,
}

impl FrozenTerritorialClaim {
    pub fn freeze(claimant: impl Into<String>, sector: impl Into<String>) -> Self {
        Self {
            claimant: claimant.into(),
            sector_description: sector.into(),
        }
    }

    /// 试图在南极扩大或新增领土主张 —— 永远被第4条冰封！
    pub fn expand_claim(&self) -> Result<(), AntarcticError> {
        Err(AntarcticError::ArticleIVClaimsAreFrozen {
            claimant: self.claimant.clone(),
        })
    }
}

/// 审查南极科考或活动申请（第1条 & 第5条）。
pub fn approve_antarctic_expedition(
    expedition_name: &str,
    activity: AntarcticActivity,
) -> Result<String, AntarcticError> {
    match activity {
        AntarcticActivity::MilitaryBaseConstruction => Err(AntarcticError::ArticleINoMilitaryActivity),
        AntarcticActivity::NuclearWasteDisposal => Err(AntarcticError::ArticleVNoNuclearActivity),
        peaceful => Ok(format!(
            "❄️ [南极条约合规] 科考队「{expedition_name}」获准开展和平活动：{:?}（企鹅群表示欢迎！）",
            peaceful
        )),
    }
}
