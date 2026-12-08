//! # 《联合国海洋法公约》(UNCLOS, 1982 — 海洋宪章)
//!
//! 被称为“海洋的宪法”，精确到海里（Nautical Mile）地划分了地球 71% 表面的所有权与借用规则：
//! - **0–12 海里**：领海（Territorial Sea, 第3条）— 外国潜艇无害通过必须浮出水面并展示国旗（第20条）！
//! - **12–24 海里**：毗连区（Contiguous Zone, 第33条）— 海关、财政、移民、卫生执法。
//! - **12–200 海里**：专属经济区（EEZ, 第57条）— 鱼、石油、风电归沿海国，但别国享有航行与飞越自由。
//! - **> 200 海里**：公海（High Seas, 第87条）— 全人类共享 `Arc<HighSeas>`，且对海盗适用**普遍管辖权**（第101/105条）！
//! - **第121条第3项**：海洋法界最值钱的 `if-else` —— 判断一块礁石到底是“岛屿”还是“岩礁”！

use std::fmt;

/// 海域法律分区。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaritimeZone {
    /// 第3条：领海（<= 12海里）
    TerritorialSea,
    /// 第33条 & 第57条：毗连区（12–24海里，同时与专属经济区重叠）
    ContiguousZoneAndEez,
    /// 第57条：专属经济区（24–200海里）
    ExclusiveEconomicZone,
    /// 第87条：公海（> 200海里）
    HighSeas,
}

impl fmt::Display for MaritimeZone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TerritorialSea => write!(f, "领海 (0–12海里，第3条：完整主权，外舰享无害通过权)"),
            Self::ContiguousZoneAndEez => write!(f, "毗连区 + 专属经济区 (12–24海里，第33/57条：海关执法 + 资源主权)"),
            Self::ExclusiveEconomicZone => write!(f, "专属经济区 EEZ (24–200海里，第57条：渔业/油气归沿海国，公海航行自由)"),
            Self::HighSeas => write!(f, "公海 (200海里以外，第87条：全人类共享，无任何国家主权)"),
        }
    }
}

/// 根据距领海基线的海里数判定法律海域分区。
pub fn classify_maritime_zone(distance_from_baseline_nm: f64) -> MaritimeZone {
    if distance_from_baseline_nm <= 12.0 {
        MaritimeZone::TerritorialSea
    } else if distance_from_baseline_nm <= 24.0 {
        MaritimeZone::ContiguousZoneAndEez
    } else if distance_from_baseline_nm <= 200.0 {
        MaritimeZone::ExclusiveEconomicZone
    } else {
        MaritimeZone::HighSeas
    }
}

/// 第20条：外国潜水艇在领海内行使无害通过权检查。
pub fn check_submarine_innocent_passage(
    distance_nm: f64,
    is_surfaced: bool,
    showing_flag: bool,
) -> Result<&'static str, &'static str> {
    if classify_maritime_zone(distance_nm) != MaritimeZone::TerritorialSea {
        return Ok("🌊 当前不在领海内，潜艇可在水下自由航行。");
    }
    if is_surfaced && showing_flag {
        Ok("🚤 [UNCLOS 第20条合规] 外国潜艇已浮出水面并高挂国旗，无害通过获准！")
    } else {
        Err("🚨 [UNCLOS 第20条违规] 领海内禁止潜航！请立刻上浮并升起国旗，否则丧失无害通过资格！")
    }
}

/// 第121条：海洋地形法律定性（决定你能不能白赚 43 万平方公里专属经济区！）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureClassification {
    /// 第121条第2项：完全岛屿，享有 12 海里领海 + 200 海里专属经济区 + 大陆架！
    FullIslandWith200NmEez,
    /// 第121条第3项：岩礁，只有 12 海里领海，没有 200 海里 EEZ！
    RockOnly12NmTerritorialSea,
    /// 第60条第8项：人工岛屿/设施，不具岛屿地位，连领海都没有（仅有 500 米安全地带）！
    ArtificialIsland500mSafetyZoneOnly,
}

/// 执行 UNCLOS 第121条第3项鉴定。
pub fn classify_ocean_feature(
    naturally_formed: bool,
    above_water_at_high_tide: bool,
    sustains_human_habitation: bool,
    has_independent_economic_life: bool,
) -> FeatureClassification {
    if !naturally_formed || !above_water_at_high_tide {
        return FeatureClassification::ArtificialIsland500mSafetyZoneOnly;
    }
    if sustains_human_habitation || has_independent_economic_life {
        FeatureClassification::FullIslandWith200NmEez
    } else {
        FeatureClassification::RockOnly12NmTerritorialSea
    }
}

/// 第101 & 105条：公海海盗普遍管辖权（任何国家军舰都可直接抓捕！）。
pub fn arrest_high_seas_pirates(
    arresting_navy: &str,
    pirate_ship: &str,
    distance_nm: f64,
) -> Result<String, &'static str> {
    if distance_nm <= 12.0 {
        return Err("当前位于他国领海内，不可直接适用第105条公海普遍管辖权，需获沿海国同意！");
    }
    Ok(format!(
        "🏴‍☠️ [UNCLOS 第105条普遍管辖权] {arresting_navy} 已在距岸 {distance_nm:.1} 海里处合法扣押海盗船「{pirate_ship}」，无需经过海盗船旗国批准！"
    ))
}
