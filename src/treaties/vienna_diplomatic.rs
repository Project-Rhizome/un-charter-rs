//! # 《维也纳外交关系公约》(Vienna Convention on Diplomatic Relations, 1961)
//!
//! 国际法中最受欢迎、最常被严格遵守的公约之一（因为大家在外都有大使馆，互相不敢乱拆）。
//!
//! - **第9条 (`PersonaNonGrata`)**：驻在国无需任何理由即可宣布外交官为“不受欢迎的人”，
//!   在 Rust 中表现为**按值夺取所有权并立刻 `drop`**！
//! - **第22条（使馆馆舍不可侵犯）**：封装在 `Embassy<T>` 中，没有大使签发 `AmbassadorConsent`，东道国连门都进不去。
//! - **第27条（外交邮袋不可开拆或扣留）**：`DiplomaticBag<T>` 刻意不实现 `Debug`，海关 X 光机直接报错！
//! - **第31条（外交管辖豁免）**：违停罚单可以开一万张，但外交官可以笑眯眯地不交。

use std::fmt;

/// 《维也纳外交关系公约》违规错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViennaDiplomaticError {
    /// 第22条：未经使馆馆长同意擅入馆舍。
    Article22InviolablePremises { embassy: String },
    /// 第27条第3项：外交邮袋不得予以开拆或扣留！
    Article27DoNotInspectDiplomaticBag { sender: String },
}

impl fmt::Display for ViennaDiplomaticError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Article22InviolablePremises { embassy } => write!(
                f,
                "🚧 [维也纳公约 第22条] [{embassy}] 馆舍不可侵犯！未经使馆馆长明示同意，东道国警务/消防人员一律不得入内！"
            ),
            Self::Article27DoNotInspectDiplomaticBag { sender } => write!(
                f,
                "🧳 [维也纳公约 第27条] 严禁对来自 [{sender}] 的外交邮袋进行开箱、扣留或 X 光透视！（哪怕里面装着一台 80 公斤的神秘浓缩咖啡机）"
            ),
        }
    }
}

impl std::error::Error for ViennaDiplomaticError {}

/// 第27条：外交邮袋（刻意不实现 `Debug`，保护最高外交机密！）。
pub struct DiplomaticBag<T> {
    sender_state: String,
    seal_number: String,
    contents: T,
}

impl<T> DiplomaticBag<T> {
    pub fn seal(sender_state: impl Into<String>, seal_number: impl Into<String>, contents: T) -> Self {
        Self {
            sender_state: sender_state.into(),
            seal_number: seal_number.into(),
            contents,
        }
    }

    /// 机场海关试图开箱或 X 光扫描外交邮袋 —— 永远被第27条拦截！
    pub fn customs_xray_inspect(&self) -> Result<&T, ViennaDiplomaticError> {
        Err(ViennaDiplomaticError::Article27DoNotInspectDiplomaticBag {
            sender: self.sender_state.clone(),
        })
    }

    /// 只有抵达本国使馆后，由本国授权人员持封条号方可拆封。
    pub fn open_at_home_embassy(self, expected_seal: &str) -> Option<T> {
        if self.seal_number == expected_seal {
            Some(self.contents)
        } else {
            None
        }
    }
}

/// 使馆馆长进入许可令牌（第22条）。
#[derive(Debug)]
pub struct AmbassadorConsent {
    _private: (),
}

/// 第22条：不可侵犯的大使馆馆舍。
#[derive(Debug)]
pub struct Embassy<T> {
    pub sending_state: String,
    pub host_city: String,
    premises_data: T,
}

impl<T> Embassy<T> {
    pub fn new(sending_state: impl Into<String>, host_city: impl Into<String>, data: T) -> Self {
        Self {
            sending_state: sending_state.into(),
            host_city: host_city.into(),
            premises_data: data,
        }
    }

    /// 馆长签发临时入内许可。
    pub fn grant_consent(&self) -> AmbassadorConsent {
        AmbassadorConsent { _private: () }
    }

    /// 东道国未经许可试图强闯使馆。
    pub fn host_police_enter_without_consent(&self) -> Result<&T, ViennaDiplomaticError> {
        Err(ViennaDiplomaticError::Article22InviolablePremises {
            embassy: format!("{}驻{}大使馆", self.sending_state, self.host_city),
        })
    }

    /// 持大使馆长签发的许可令牌合法进入。
    pub fn enter_with_consent(&self, _consent: &AmbassadorConsent) -> &T {
        &self.premises_data
    }
}

/// 第9条驱逐令回执。
#[derive(Debug, Clone)]
pub struct PersonaNonGrataOrder {
    pub diplomat_name: String,
    pub sending_state: String,
    pub departure_deadline_hours: u8,
    pub reason_provided: &'static str,
}

/// 享有外交豁免权的外交官（第29 & 31条）。
#[derive(Debug)]
pub struct Diplomat {
    pub name: String,
    pub sending_state: String,
    pub unpaid_parking_tickets: u32,
}

impl Diplomat {
    pub fn new(name: impl Into<String>, sending_state: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            sending_state: sending_state.into(),
            unpaid_parking_tickets: 0,
        }
    }

    /// 第31条：开具违停罚单（由于外交豁免权，只能默默记账，无法强制收款）。
    pub fn receive_parking_ticket(&mut self) -> String {
        self.unpaid_parking_tickets += 1;
        format!(
            "🚗 [第31条外交豁免] 交警给 {} ({}) 的外交车牌贴了第 {} 张违停罚单。外交官礼貌微笑并援引第31条豁免权拒付。",
            self.name, self.sending_state, self.unpaid_parking_tickets
        )
    }

    /// 第9条：宣布为“不受欢迎的人”(Persona Non Grata)！
    ///
    /// 注意签名接收 `self`（夺取所有权）：外交官实例在驻在国作用域内被立刻销毁 (`drop`)，
    /// 而且依据第9条第1项，**无需说明任何理由**！
    pub fn declare_persona_non_grata(self) -> PersonaNonGrataOrder {
        PersonaNonGrataOrder {
            diplomat_name: self.name,
            sending_state: self.sending_state,
            departure_deadline_hours: 48,
            reason_provided: "依《维也纳外交关系公约》第9条，本国无需说明任何理由。祝旅途愉快！",
        }
    }
}
