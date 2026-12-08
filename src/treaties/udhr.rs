//! # 《世界人权宣言》(Universal Declaration of Human Rights, 1948)
//!
//! 1948年12月10日由联合国大会第217A(III)号决议通过。
//!
//! - **第1条 & 第2条**：通过 Rust 的 Blanket Impl (`impl<T: HumanBeing> HumanRights for T`)
//!   实现“人人生而自由，在尊严和权利上一律平等”，**编译期不接受任何歧视性 `where` 约束**！
//! - **第24条**：庄严保障休息与带薪休假权，直接向 996 发出国际法警告。
//! - **法律性质**：虽然原始形式为联大非约束性决议，但如今大部分内容已升级为“习惯国际法”
//!   ——相当于从 `#[unstable]` 正式稳定进了 `std`！

use std::fmt;

/// 原始 1948 联大决议本身并非传统条约，但已深度融入习惯国际法。
pub const IS_ORIGINAL_HARD_TREATY: bool = false;
pub const EVOLVED_INTO_CUSTOMARY_LAW: bool = true;
pub const ADOPTED_DATE: &str = "1948-12-10 (Paris, Palais de Chaillot)";

/// 只要你是人类（实现此标记 trait），自动零条件获得全部基本人权！
pub trait HumanBeing {
    fn name(&self) -> &str;
}

/// 违反《世界人权宣言》时的错误类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HumanRightsError {
    /// 第24条违规：过度加班剥夺休息与闲暇权。
    Article24OverworkViolation { person: String, weekly_hours: u8 },
}

impl fmt::Display for HumanRightsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Article24OverworkViolation {
                person,
                weekly_hours,
            } => write!(
                f,
                "🚨 [世界人权宣言 第24条警告] [{person}] 本周工作高达 {weekly_hours} 小时！第24条明文规定：人人有享受休息和闲暇的权利，包括工作时间有合理限制和定期给薪休假！请立刻合上电脑！"
            ),
        }
    }
}

impl std::error::Error for HumanRightsError {}

/// 《世界人权宣言》核心权利 Trait。
pub trait HumanRights: HumanBeing {
    /// 第1条：人人生而自由，在尊严和权利上一律平等。
    fn article_1_born_free_and_equal(&self) -> bool {
        true
    }

    /// 第19条：人人有权享有主张和发表意见的自由（包括在网络上合法吐槽编译器报错）。
    fn article_19_express_opinion(&self, opinion: &str) -> String {
        format!(
            "🗣️ [第19条言论自由] {} 依法发表观点：「{opinion}」",
            self.name()
        )
    }

    /// 第24条：休息与闲暇权审计器（超过 48 小时/周自动触发人权警告！）。
    fn article_24_check_work_life_balance(&self, weekly_hours: u8) -> Result<String, HumanRightsError> {
        if weekly_hours > 48 {
            return Err(HumanRightsError::Article24OverworkViolation {
                person: self.name().to_string(),
                weekly_hours,
            });
        }
        Ok(format!(
            "🏖️ [第24条合宪] {} 本周仅工作 {weekly_hours} 小时，充分享受了休息与带薪休假权！",
            self.name()
        ))
    }
}

// Blanket Implementation：第2条不歧视原则的终极 Rust 表达——
// 没有任何 `where T: Rich + UsesVim` 之类的附加条件！
impl<T: HumanBeing> HumanRights for T {}

/// 一个普通的地球公民（也是 Rust 程序员）。
#[derive(Debug, Clone)]
pub struct EarthCitizen {
    pub full_name: String,
    pub favorite_editor: String,
}

impl HumanBeing for EarthCitizen {
    fn name(&self) -> &str {
        &self.full_name
    }
}
