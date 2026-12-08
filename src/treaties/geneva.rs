//! # 《日内瓦公约》(Geneva Conventions, 1949)
//!
//! 国际人道法（IHL）的核心基石——“即使在战争中也有底线”。
//!
//! - **类型系统区分战斗员与受保护人员**：`CombatantTarget` trait 只为军事目标实现，
//!   绝不为 `Civilian`（平民）或 `FieldMedic`（医护人员）实现——攻击平民直接构成**编译期类型错误**！
//! - **第三公约第17条（战俘审讯限制）**：战俘只需回答 4 个字段：姓名、军衔、出生日期、军籍编号。
//! - **第一公约第38/44/53条（红十字标志保护）**：独立游戏开发者在血包上画白底红十字？
//!   直接触发瑞士红十字会法务部的日内瓦公约违规警告！

use std::fmt;

/// 标记可合法交战的军事目标（受保护人员严禁实现此 trait！）。
pub trait LawfulMilitaryTarget {
    fn designation(&self) -> &str;
}

/// 合法军事设施（实现了 `LawfulMilitaryTarget`）。
#[derive(Debug, Clone)]
pub struct MilitaryRadar {
    pub callsign: String,
}

impl LawfulMilitaryTarget for MilitaryRadar {
    fn designation(&self) -> &str {
        &self.callsign
    }
}

/// 平民（受日内瓦第四公约绝对保护 —— 刻意不实现 `LawfulMilitaryTarget`！）。
#[derive(Debug, Clone)]
pub struct Civilian {
    pub name: String,
}

/// 战地医护人员（受日内瓦第一公约绝对保护 —— 刻意不实现 `LawfulMilitaryTarget`！）。
#[derive(Debug, Clone)]
pub struct FieldMedic {
    pub name: String,
}

/// 仅接受实现了 `LawfulMilitaryTarget` 的目标；若试图传入 `&Civilian` 或 `&FieldMedic`，`rustc` 会直接拒绝编译！
pub fn validate_target<T: LawfulMilitaryTarget>(target: &T) -> String {
    format!(
        "🎯 [国际人道法区分原则通过] 目标 [{}] 已通过类型系统校验为合法军事目标。",
        target.designation()
    )
}

/// 日内瓦第三公约：战俘（Prisoner of War）。
#[derive(Debug, Clone)]
pub struct PrisonerOfWar {
    pub full_name: String,
    pub rank: String,
    pub birth_date: String,
    pub serial_number: String,
    /// 绝密军事机密（第17条规定：不得施压逼问此私有字段！）
    #[allow(dead_code)]
    secret_battle_plan: String,
}

impl PrisonerOfWar {
    pub fn new(
        full_name: impl Into<String>,
        rank: impl Into<String>,
        birth_date: impl Into<String>,
        serial_number: impl Into<String>,
        secret_battle_plan: impl Into<String>,
    ) -> Self {
        Self {
            full_name: full_name.into(),
            rank: rank.into(),
            birth_date: birth_date.into(),
            serial_number: serial_number.into(),
            secret_battle_plan: secret_battle_plan.into(),
        }
    }

    /// 第三公约第17条：战俘被讯问时，仅须告知姓名、军衔、出生日期及军籍编号。
    pub fn interrogate_under_article_17(&self) -> (&str, &str, &str, &str) {
        (
            &self.full_name,
            &self.rank,
            &self.birth_date,
            &self.serial_number,
        )
    }
}

/// 独立游戏血包图标颜色检查（互联网最著名的日内瓦公约冷知识！）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MedkitIconStyle {
    /// 白底红十字（日内瓦第一公约第53条严禁商业/游戏滥用！）
    RedCrossOnWhite,
    /// 白底绿十字（安全！比如《星露谷》《Among Us》整改后的版本）
    GreenCrossOnWhite,
    /// 爱心或红底白十字/药丸图标（安全！）
    HeartOrPill,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenevaViolation {
    /// 独立游戏开发者最容易不小心犯下的“战争罪”级别法务警告！
    Article53RedCrossMisuseInIndieGame { game_title: String },
}

impl fmt::Display for GenevaViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Article53RedCrossMisuseInIndieGame { game_title } => write!(
                f,
                "🩹 [日内瓦第一公约 第53条法务警告！] 你的独立游戏《{game_title}》竟然在血包上画了白底红十字！请立刻连夜发补丁改成绿十字或爱心，否则国际红十字会法务函马上寄到！"
            ),
        }
    }
}

impl std::error::Error for GenevaViolation {}

/// 审查独立游戏的美术资源是否意外违反《日内瓦公约》。
pub fn audit_indie_game_medkit(
    game_title: &str,
    icon: MedkitIconStyle,
) -> Result<String, GenevaViolation> {
    match icon {
        MedkitIconStyle::RedCrossOnWhite => {
            Err(GenevaViolation::Article53RedCrossMisuseInIndieGame {
                game_title: game_title.to_string(),
            })
        }
        MedkitIconStyle::GreenCrossOnWhite | MedkitIconStyle::HeartOrPill => Ok(format!(
            "✅ [日内瓦公约合规] 游戏《{game_title}》使用 {:?} 作为血包图标，成功避免在 Steam 发售当天触发日内瓦公约警告！",
            icon
        )),
    }
}
