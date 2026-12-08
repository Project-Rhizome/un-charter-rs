//! # `un-charter` CLI — 联合国宪章 Rust 运行时引擎
//!
//! 支持四种模式：
//! - `cargo run` / `--demo`：运行七幕爆笑联合国宪章全流程演示剧场
//! - `cargo run -- --treaties`：运行《国际法宇宙大巡礼》（人权、维也纳外交、日内瓦、海洋法、外层空间、条约法&巴黎协定、南极条约）
//! - `cargo run -- -i` / `--interactive`：进入交互式“联合国秘书长模拟器”
//! - `cargo run -- --bench`：多线程无锁压测“深切关切™”吞吐量（Blazingly Fast Diplomacy!）

use std::io::{self, Write};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use un_charter_rs::amendment::{
    ProposedAmendment, attempt_article_108_amendment, enemy_states_clause_status,
};
use un_charter_rs::general_assembly::{GaVote, GeneralAssembly, QuestionType};
use un_charter_rs::organs::{
    CommitteeNode, IcjDecision, InternationalCourtOfJustice, SecretaryGeneral,
};
use un_charter_rs::preamble::{CHARTER_EFFECTIVE_DATE, CHARTER_SIGNED_DATE, Preamble, ScourgeOfWar};
use un_charter_rs::security_council::{
    ChapterBasis, ChapterVIIEscalation, CouncilVote, MatterKind, P5, SanctionKind, SecurityCouncil,
    invoke_article_51_self_defense,
};
use un_charter_rs::sovereignty::{MembershipStatus, SovereignState};
use un_charter_rs::treaties::antarctic::{
    AntarcticActivity, FrozenTerritorialClaim, approve_antarctic_expedition,
};
use un_charter_rs::treaties::geneva::{
    MedkitIconStyle, MilitaryRadar, PrisonerOfWar, audit_indie_game_medkit, validate_target,
};
use un_charter_rs::treaties::outer_space::{
    CelestialBody, OrbitalPayload, authorize_orbital_launch, calculate_space_debris_liability,
    claim_celestial_sovereignty,
};
use un_charter_rs::treaties::paris_climate::{ParisNdcPledge, TreatySubject, ValidTreaty};
use un_charter_rs::treaties::udhr::{EarthCitizen, HumanRights};
use un_charter_rs::treaties::unclos::{
    arrest_high_seas_pirates, check_submarine_innocent_passage, classify_maritime_zone,
    classify_ocean_feature,
};
use un_charter_rs::treaties::vienna_diplomatic::{Diplomat, DiplomaticBag, Embassy};

const CYAN: &str = "\x1b[36m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";
const MAGENTA: &str = "\x1b[35m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

fn print_banner() {
    println!(
        "{CYAN}{BOLD}╔══════════════════════════════════════════════════════════════════════╗"
    );
    println!(
        "║   🌍🦀  UN-CHARTER-RS v1945.10.24  —  用 RUST 重写《联合国宪章》     ║"
    );
    println!(
        "║   Blazingly Fast™ · Memory-Safe Geopolitics · Zero-Cost Diplomacy    ║"
    );
    println!(
        "╚══════════════════════════════════════════════════════════════════════╝{RESET}"
    );
    println!(
        "{DIM}签署日：{CHARTER_SIGNED_DATE} | 生效日：{CHARTER_EFFECTIVE_DATE} | 编译特性：无借用冲突、零GC、一票否决原生支持{RESET}\n"
    );
}

fn section(title: &str) {
    println!("\n{YELLOW}{BOLD}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{RESET}");
    println!("{YELLOW}{BOLD}▶ {title}{RESET}");
    println!("{YELLOW}{BOLD}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{RESET}");
}

fn print_help() {
    print_banner();
    println!("用法: un-charter [选项]\n");
    println!("选项:");
    println!("  --demo           运行七幕爆笑联合国宪章全流程演示（默认模式）");
    println!("  --treaties       运行《国际法宇宙大巡礼》（7大经典国际公约全展示）");
    println!("  -i, --interactive 进入交互式“联合国秘书长模拟器”，亲自体验一票否决、修宪死锁与国际公约");
    println!("  --bench          运行多线程“深切关切™”极限性能压测（Blazingly Fast!）");
    println!("  -h, --help       显示本帮助信息");
}

fn create_sample_states() -> Vec<SovereignState> {
    let mut atlantis = SovereignState::new("亚特兰蒂斯王国", "AT", MembershipStatus::AdmittedMember, 12000);
    atlantis.dues_arrears_years = 3; // 欠费3年，触发第19条停权！

    let observer = SovereignState::new("南极企鹅观察团", "AQ", MembershipStatus::PermanentObserver, 14_000_000);

    vec![
        SovereignState::new("中国", "CN", MembershipStatus::FoundingMember1945, 9_600_000),
        SovereignState::new("法国", "FR", MembershipStatus::FoundingMember1945, 551_695),
        SovereignState::new("俄罗斯", "RU", MembershipStatus::FoundingMember1945, 17_098_242),
        SovereignState::new("英国", "GB", MembershipStatus::FoundingMember1945, 243_610),
        SovereignState::new("美国", "US", MembershipStatus::FoundingMember1945, 9_833_517),
        SovereignState::new("巴西", "BR", MembershipStatus::FoundingMember1945, 8_515_767),
        SovereignState::new("意大利", "IT", MembershipStatus::AdmittedMember, 301_340),
        SovereignState::new("夏威夷披萨共和国", "HP", MembershipStatus::AdmittedMember, 28_311),
        atlantis,
        observer,
    ]
}

fn run_demo() {
    print_banner();
    let sg = SecretaryGeneral::new("费里斯·古特雷斯 (Ferris Guterres)");

    // =========================================================================
    // 第一幕：序言与主权借用检查
    // =========================================================================
    section("第一幕：序言启动 & 借用检查器保卫领土完整（序言 + 第一章第2条）");
    let preamble = Preamble::san_francisco_1945();
    println!("📜 宪章决心共 {} 条，宗旨 {} 条，已零拷贝加载至内存。", preamble.determinations.len(), preamble.ends.len());

    let threat = ScourgeOfWar::CulinaryHeresy("披萨上放菠萝".to_string());
    if let Ok(msg) = preamble.save_succeeding_generations(threat) {
        println!("{GREEN}✅ {msg}{RESET}");
    }

    let mut states = create_sample_states();
    println!("{}", states[6].territory.diplomatic_visit("法国美食代表团"));
    println!("{}", states[6].territory.exercise_sovereignty("颁布《禁止向披萨添加热带水果基本法》"));

    if let Err(e) = states[7].attempt_unilateral_invasion(&states[6]) {
        println!("{RED}{e}{RESET}");
    }
    if let Err(e) = states[7].inspect_foreign_domestic_affairs(&states[6]) {
        println!("{MAGENTA}{e}{RESET}");
    }

    // =========================================================================
    // 第二幕：联合国大会（第18条投票、第19条欠费停权、零成本执行）
    // =========================================================================
    section("第二幕：第81届联合国大会紧急辩论（第四章 第18 & 19条）");
    let mut ga = GeneralAssembly::new(81, states);
    let proposal = "宣布『在披萨上放菠萝』构成对人类味蕾和平之威胁";
    println!("🗳️  表决提案：《{proposal}》（重要问题：需 2/3 多数）");

    let ballots = [
        ("CN", GaVote::Abstain),
        ("FR", GaVote::Yes),
        ("RU", GaVote::Yes),
        ("GB", GaVote::Yes),
        ("US", GaVote::No),
        ("BR", GaVote::Yes),
        ("IT", GaVote::Yes),
        ("HP", GaVote::No),
        ("AT", GaVote::Yes), // 亚特兰蒂斯欠费3年，将被第19条拦下！
        ("AQ", GaVote::Yes), // 企鹅观察团无投票权！
    ];

    match ga.vote(proposal, QuestionType::Important, &ballots) {
        Ok(res) => {
            println!(
                "{GREEN}🎉 决议 [{}] 通过！赞成 {} / 反对 {} / 弃权 {}（注：弃权按议事规则第86条不计入分母）{RESET}",
                res.number, res.yes_votes, res.no_votes, res.abstentions
            );
            for (_who, err) in &res.disqualified_voters {
                println!("   {YELLOW}↳ 拦截无效选票：{err}{RESET}");
            }
            let report = res.enforce();
            println!("{CYAN}   ↳ 调用 .enforce()：{RESET}{}", report.moral_authority_message);
            println!(
                "{DIM}   ↳ 统计：实际强制力 = {}，打印六语精装 PDF = {} 份{RESET}",
                report.actual_enforcement_power, report.pdf_copies_printed
            );
        }
        Err(e) => println!("{RED}{e}{RESET}"),
    }

    // =========================================================================
    // 第三幕：安理会风云（第27条程序免疫否决 vs 实质一票否决 vs 1946弃权惯例）
    // =========================================================================
    section("第三幕：安全理事会紧急会议（第五章 第27条：一票否决的艺术）");
    let mut sc = SecurityCouncil::standard_15_members();

    // 3.1 程序性表决：五常投反对票也无法否决！
    println!("{BOLD}[场景 3.1] 程序性表决（第27条第2项）：决定今天安理会午餐是否点中餐{RESET}");
    let proc_ballots = [
        ("CN", CouncilVote::Yes),
        ("FR", CouncilVote::Veto("坚决要求吃法式鹅肝！".to_string())), // 程序事项中否决无效！
        ("RU", CouncilVote::Yes),
        ("GB", CouncilVote::Yes),
        ("US", CouncilVote::Yes),
        ("DZ", CouncilVote::Yes),
        ("DK", CouncilVote::Yes),
        ("GR", CouncilVote::Yes),
        ("GY", CouncilVote::Yes),
        ("PK", CouncilVote::Yes),
        ("PA", CouncilVote::Yes),
        ("KR", CouncilVote::Yes),
        ("SL", CouncilVote::Yes),
        ("SI", CouncilVote::Yes),
        ("SO", CouncilVote::Yes),
    ];
    match sc.vote("安理会午餐采购议程（程序事项）", MatterKind::Procedural, ChapterBasis::ChapterVI, &proc_ballots) {
        Ok(res) => {
            println!(
                "{GREEN}✅ 程序决议 [{}] 以 {} 票赞成、{} 票反对通过！（尽管法国怒拍否决键，但程序事项免疫否决权！）{RESET}",
                res.number, res.yes_votes, res.no_votes
            );
        }
        Err(e) => println!("{RED}{e}{RESET}"),
    }

    // 3.2 实质性表决：遭遇一票否决！
    println!("\n{BOLD}[场景 3.2] 实质性表决（第27条第3项）：要求火星殖民地立即停火并归还土豆田{RESET}");
    let veto_ballots = [
        ("CN", CouncilVote::Yes),
        ("FR", CouncilVote::Yes),
        ("RU", CouncilVote::Yes),
        ("GB", CouncilVote::Yes),
        ("US", CouncilVote::Veto("火星土豆涉及我方星际核心利益，草案严重失衡！".to_string())),
        ("DZ", CouncilVote::Yes),
        ("DK", CouncilVote::Yes),
        ("GR", CouncilVote::Yes),
        ("GY", CouncilVote::Yes),
        ("PK", CouncilVote::Yes),
        ("PA", CouncilVote::Yes),
        ("KR", CouncilVote::Yes),
        ("SL", CouncilVote::Yes),
        ("SI", CouncilVote::Yes),
        ("SO", CouncilVote::Yes),
    ];
    match sc.vote("火星土豆田停火草案", MatterKind::Substantive, ChapterBasis::ChapterVII, &veto_ballots) {
        Ok(_) => unreachable!(),
        Err(e) => println!("{RED}{e}{RESET}"),
    }

    // 3.3 罕见奇迹：五常部分弃权（1946 Hyrum's Law），第七章决议通过！
    println!("\n{BOLD}[场景 3.3] 实质性表决：打击公海海盗抢劫海底光纤（五常2国弃权，触发1946年惯例！）{RESET}");
    let ch7_ballots = [
        ("CN", CouncilVote::Yes),
        ("FR", CouncilVote::Yes),
        ("RU", CouncilVote::Abstain), // 按1946年国际法 Hyrum's Law，弃权不否决！
        ("GB", CouncilVote::Yes),
        ("US", CouncilVote::Abstain),
        ("DZ", CouncilVote::Yes),
        ("DK", CouncilVote::Yes),
        ("GR", CouncilVote::Yes),
        ("GY", CouncilVote::Yes),
        ("PK", CouncilVote::Yes),
        ("PA", CouncilVote::Yes),
        ("KR", CouncilVote::Yes),
        ("SL", CouncilVote::Yes),
        ("SI", CouncilVote::Veto("我也想按按看这个红按钮！".to_string())), // 非常任贴纸按钮彩蛋！
        ("SO", CouncilVote::Yes),
    ];
    match sc.vote("公海海底光纤保护与维和行动", MatterKind::Substantive, ChapterBasis::ChapterVII, &ch7_ballots) {
        Ok(res) => {
            println!(
                "{GREEN}✅ 第七章强制决议 [{}] 获通过！赞成 {} / 反对 {} / 弃权 {}{RESET}",
                res.number, res.yes_votes, res.no_votes, res.abstentions
            );
            println!(
                "{DIM}   ↳ 1946年 Hyrum's Law 生效：五常弃权国 {:?} 未触发否决！{RESET}",
                res.p5_abstentions_via_hyrums_law
            );
            for laugh in &res.fake_veto_attempts {
                println!("{MAGENTA}   ↳ 彩蛋日志：{laugh}{RESET}");
            }

            // =========================================================================
            // 第四幕：第七章 Typestate 状态机升级 & 第47条军事参谋团 & 第51条自卫
            // =========================================================================
            section("第四幕：第七章 Typestate 强制升级管道（第39 → 41 → 42 → 47 → 51条）");
            let stage39 = ChapterVIIEscalation::determine_threat(&res).expect("Chapter VII resolution");
            println!("📌 [第39条] 已正式断定对国际和平与安全构成威胁：{}", stage39.crisis_name);

            let stage41 = stage39.impose_article_41_sanctions(vec![
                SanctionKind::AssetFreeze,
                SanctionKind::ArmsEmbargo,
                SanctionKind::BanFromEurovisionAndWorldCup,
            ]);
            println!("📌 [第41条] 已施加非武力制裁措施：");
            for s in &stage41.sanctions {
                println!("   • {s}");
            }

            let (_stage42, mandate) = stage41.escalate_to_article_42_force();
            println!(
                "{GREEN}📌 [第42条] 制裁不足以恢复和平，已签发不可伪造权限令牌 PeacekeepingMandate (决议号: {})！{RESET}",
                mandate.resolution_id()
            );
            let peacekeeper = SovereignState::new("蓝盔联合特遣队", "UN", MembershipStatus::FoundingMember1945, 0);
            println!("   {}", peacekeeper.deploy_blue_helmets(&mandate, "亚丁湾海底光缆区"));

            #[allow(deprecated)]
            {
                let mut msc = un_charter_rs::security_council::MilitaryStaffCommittee::since_1947();
                println!("   {DIM}{}{RESET}", msc.hold_biweekly_meeting());
            }

            let self_defense_token = invoke_article_51_self_defense("和平岛国", "海盗船队");
            println!("   {}", peacekeeper.exercise_article_51_defense(&self_defense_token));
        }
        Err(e) => println!("{RED}{e}{RESET}"),
    }

    // =========================================================================
    // 第五幕：其余四大机关巡礼（经社、托管、国际法院、秘书处）
    // =========================================================================
    section("第五幕：联合国其余主要机关巡礼（第十、十三、十四、十五章）");

    let chain = CommitteeNode::spawn_bureaucracy_chain(4, "全球气候与咖啡豆价格");
    println!(
        "🏢 [经社理事会 ECOSOC] 已安全在堆上(Box<T>)生成 {} 层嵌套官僚委员会（零栈溢出）：",
        chain.depth()
    );
    println!("   顶层：[{}] {}", chain.acronym, chain.name);

    #[allow(deprecated)]
    {
        let trusteeship = un_charter_rs::organs::TrusteeshipCouncil::open_dusty_door();
        println!("{}", trusteeship.knock_on_door());
    }

    let icj = InternationalCourtOfJustice::hague_peace_palace();
    if let IcjDecision::ContentiousJudgment { note, .. } =
        icj.adjudicate_and_enforce("南太平洋珊瑚礁划界案", "珊瑚国", "某有后台的大国", true)
    {
        println!("{note}");
    }

    let alert = sg.invoke_article_99("全球AI大模型算力军备竞赛");
    println!("{RED}{}{RESET}", alert.warning);
    let receipt = sg.express_deep_concern("外星文明拒绝签署《巴黎气候协定》");
    println!("{CYAN}{}{RESET}", receipt.statement);

    println!("\n🌐 [第111条] 同步六种正式语文“深切关切”通稿：");
    for (lang, text) in SecretaryGeneral::deep_concern_in_six_languages() {
        println!("   • {lang:<18} => {text}");
    }

    // =========================================================================
    // 第六幕：第十八章修宪死锁（第108条） & 第十七章1945技术债
    // =========================================================================
    section("第六幕：宪章修正案 Catch-22 死锁（第108条）& 敌国条款技术债");
    println!("{}", enemy_states_clause_status());

    let abolish_result = attempt_article_108_amendment(
        ProposedAmendment::AbolishP5Veto,
        97, // 193国里97%都支持！
        [
            (P5::China, false),
            (P5::France, false),
            (P5::Russia, false),
            (P5::UnitedKingdom, false),
            (P5::UnitedStates, false),
        ],
    );
    if let Err(e) = abolish_result {
        println!("{RED}{e}{RESET}");
    }

    let rust_rewrite_result = attempt_article_108_amendment(
        ProposedAmendment::RewriteCharterInRust,
        100,
        [
            (P5::China, true),
            (P5::France, true),
            (P5::Russia, true),
            (P5::UnitedKingdom, true),
            (P5::UnitedStates, true),
        ],
    );
    if let Ok(msg) = rust_rewrite_result {
        println!("{GREEN}{msg}{RESET}");
    }

    // =========================================================================
    // 第七幕：运行时遥测大屏
    // =========================================================================
    section("第七幕：UN-CHARTER-RS 运行时遥测面板");
    println!("  📊 联大通过决议数：{}（其中强制执行数：0）", ga.resolutions_passed.len());
    println!("  🔨 安理会累计否决次数：{}", sc.vetoes_cast_total);
    println!("  🎤 秘书长累计表达深切关切：{} 次", sg.total_concerns_expressed());
    println!("  🦀 内存泄漏：0 bytes | 数据竞争：0 | 世界大战阻止次数：>= 1");
    println!(
        "\n{DIM}提示：运行 `cargo run -- --treaties` 浏览7大经典国际法公约，`cargo run -- -i` 扮演秘书长，或 `cargo run -- --bench` 压测深切关切！{RESET}"
    );
}

fn run_treaties_showcase() {
    print_banner();
    println!("{CYAN}{BOLD}📚 欢迎来到《国际法宇宙大巡礼》— 7 大核心国际公约 Rust 强类型实演！{RESET}");

    // 1. 世界人权宣言 (1948)
    section("1. 《世界人权宣言》(UDHR, 1948) — Blanket Impl 赋权 & 第24条反 996 审计");
    let dev = EarthCitizen {
        full_name: "加班的 Rust 程序员小王".to_string(),
        favorite_editor: "Neovim".to_string(),
    };
    println!(
        "✅ 第1条：生而自由平等 = {} | {}",
        dev.article_1_born_free_and_equal(),
        dev.article_19_express_opinion("借用检查器比甲方讲道理多了！")
    );
    if let Err(e) = dev.article_24_check_work_life_balance(72) {
        println!("{RED}{e}{RESET}");
    }
    if let Ok(msg) = dev.article_24_check_work_life_balance(40) {
        println!("{GREEN}{msg}{RESET}");
    }

    // 2. 维也纳外交关系公约 (1961)
    section("2. 《维也纳外交关系公约》(1961) — 外交邮袋、使馆禁区、罚单豁免与按值驱逐");
    let bag = DiplomaticBag::seal("某神秘大国", "SEAL-007", "绝密电报 + 一台80公斤浓缩咖啡机");
    if let Err(e) = bag.customs_xray_inspect() {
        println!("{YELLOW}{e}{RESET}");
    }
    let embassy = Embassy::new("波尔多红酒共和国", "日内瓦", "使馆机密服务器");
    if let Err(e) = embassy.host_police_enter_without_consent() {
        println!("{RED}{e}{RESET}");
    }
    let consent = embassy.grant_consent();
    println!("{GREEN}✅ 获使馆馆长签发许可后合法入内，发现：{}{RESET}", embassy.enter_with_consent(&consent));

    let mut diplomat = Diplomat::new("范德彪参赞", "某国");
    println!("{}", diplomat.receive_parking_ticket());
    println!("{}", diplomat.receive_parking_ticket());
    let png_order = diplomat.declare_persona_non_grata();
    println!(
        "{MAGENTA}✈️ [第9条 Persona Non Grata] {} 已被按值 move 出驻在国作用域！限期 {} 小时离境。理由：{}{RESET}",
        png_order.diplomat_name, png_order.departure_deadline_hours, png_order.reason_provided
    );

    // 3. 日内瓦公约 (1949)
    section("3. 《日内瓦公约》(1949) — 编译期人道法区分、战俘4字段 & 独立游戏红十字雷区");
    let radar = MilitaryRadar {
        callsign: "雷达站-Alpha".to_string(),
    };
    println!("{}", validate_target(&radar));
    let pow = PrisonerOfWar::new("约翰·多伊", "上尉", "1998-04-01", "SN-424242", "绝密计划：周二吃炸鸡");
    let (name, rank, dob, serial) = pow.interrogate_under_article_17();
    println!("🪖 [第三公约第17条] 战俘依法仅回答：姓名={name} | 军衔={rank} | 生日={dob} | 编号={serial}");
    if let Err(e) = audit_indie_game_medkit("像素大逃杀", MedkitIconStyle::RedCrossOnWhite) {
        println!("{RED}{e}{RESET}");
    }
    if let Ok(ok) = audit_indie_game_medkit("像素大逃杀 v1.0.1热修版", MedkitIconStyle::GreenCrossOnWhite) {
        println!("{GREEN}{ok}{RESET}");
    }

    // 4. 联合国海洋法公约 (UNCLOS, 1982)
    section("4. 《联合国海洋法公约》(UNCLOS, 1982) — 精确海里分区、潜艇上浮 & 岛礁鉴定");
    for nm in [6.0, 18.0, 150.0, 250.0] {
        println!("🧭 距领海基线 {nm:>5.1} 海里 => {}", classify_maritime_zone(nm));
    }
    if let Err(e) = check_submarine_innocent_passage(8.0, false, false) {
        println!("{RED}{e}{RESET}");
    }
    let rock = classify_ocean_feature(true, true, false, false);
    println!("🪨 [第121条第3项] 高潮露出水面但无法住人的光秃秃礁石鉴定结果：{rock:?}（别想白嫖200海里EEZ！）");
    if let Ok(msg) = arrest_high_seas_pirates("联合护航舰队", "黑珍珠号", 320.0) {
        println!("{GREEN}{msg}{RESET}");
    }

    // 5. 外层空间条约 (1967) & 空间责任公约 (1972)
    section("5. 《外层空间条约》(1967) & 《月球协定》(1979) — 粉碎网购月球地契 & 太空砸牛棚赔款");
    if let Err(e) = claim_celestial_sovereignty("花29.99美元网购月球地契的冤大头", CelestialBody::Moon) {
        println!("{RED}{e}{RESET}");
    }
    if let Err(e) = authorize_orbital_launch("某反派集团", OrbitalPayload::OrbitalDeathRayWmd) {
        println!("{RED}{e}{RESET}");
    }
    if let Ok(ok) = authorize_orbital_launch("国际空间站补给局", OrbitalPayload::SpaceEspressoMachine) {
        println!("{GREEN}{ok}{RESET}");
    }
    println!("{}", calculate_space_debris_liability("火箭发射国", "牧场邻国", "一头受到惊吓的奶牛与谷仓", 88_000));
    #[allow(deprecated)]
    {
        println!("{DIM}{}{RESET}", un_charter_rs::treaties::outer_space::check_1979_moon_agreement_ratifiers());
    }

    // 6. 维也纳条约法公约 (VCLT, 1969) & 巴黎协定 (2015)
    section("6. 《维也纳条约法公约》(1969) & 《巴黎协定》(2015) — 强行法拦截 & 12个月退群冷却");
    if let Err(e) = ValidTreaty::ratify(
        "关于公海合法抢劫的秘密协定",
        vec!["坏蛋甲".to_string(), "坏蛋乙".to_string()],
        TreatySubject::LegalizePiracyOrSlavery,
    ) {
        println!("{RED}{e}{RESET}");
    }
    if let Ok(treaty) = ValidTreaty::ratify(
        "亚太免签与火锅文化交流条约",
        vec!["中国".to_string(), "新加坡".to_string()],
        TreatySubject::MutualVisaExemption,
    ) {
        println!("{GREEN}{}{RESET}", treaty.enforce_pacta_sunt_servanda());
        println!("{DIM}{}{RESET}", treaty.invoke_article_62_rebus_sic_stantibus("外星舰队突然降临"));
    }
    let mut ndc = ParisNdcPledge::submit("碳中和模范国", 2050);
    println!("{}", ndc.global_stocktake_report());
    println!("{YELLOW}{}{RESET}", ndc.initiate_article_28_withdrawal());

    // 7. 南极条约 (1959)
    section("7. 《南极条约》(1959) — 企鹅非军事区 & 第4条领土主张法律冷冻柜");
    if let Err(e) = approve_antarctic_expedition("钢铁要塞队", AntarcticActivity::MilitaryBaseConstruction) {
        println!("{RED}{e}{RESET}");
    }
    if let Ok(ok) = approve_antarctic_expedition("企鹅普查科考队", AntarcticActivity::PenguinPopulationCensus) {
        println!("{GREEN}{ok}{RESET}");
    }
    let frozen = FrozenTerritorialClaim::freeze("某1950年代探险国", "南极冰原扇区 X");
    if let Err(e) = frozen.expand_claim() {
        println!("{CYAN}{e}{RESET}");
    }
}

fn run_benchmark() {
    print_banner();
    section("🔥 Blazingly Fast Diplomacy™ — 多线程『深切关切』极限性能压测");

    let threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let iterations_per_thread: u64 = 2_000_000;
    let total_target = iterations_per_thread * threads as u64;

    println!(
        "⚡ 正在使用 {BOLD}{threads}{RESET} 个 CPU 核心并发调用 `SecretaryGeneral::express_deep_concern_blazingly_fast()`..."
    );
    println!("   目标次数：{total_target} 次无锁原子深切关切（基于 AtomicU64，零内存分配、零数据竞争）");

    let sg = Arc::new(SecretaryGeneral::new("Ferris 8000 极速秘书长"));
    let start = Instant::now();

    thread::scope(|s| {
        for _ in 0..threads {
            let sg_ref = Arc::clone(&sg);
            s.spawn(move || {
                for _ in 0..iterations_per_thread {
                    std::hint::black_box(sg_ref.express_deep_concern_blazingly_fast());
                }
            });
        }
    });

    let elapsed = start.elapsed();
    let total = sg.total_concerns_expressed();
    let per_sec = (total as f64) / elapsed.as_secs_f64();

    println!("\n{GREEN}{BOLD}✅ 压测完成！{RESET}");
    println!("   • 累计输出深切关切：{BOLD}{total}{RESET} 次");
    println!("   • 总耗时：{:.3} 秒", elapsed.as_secs_f64());
    println!("   • 外交吞吐量：{CYAN}{BOLD}{:.2} 百万次深切关切 / 秒{RESET}", per_sec / 1_000_000.0);
    println!("   • 实际解决的国际争端数量：{YELLOW}{BOLD}0{RESET}（符合 1945 原版宪章行为规范！）");
}

fn prompt_line(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
    input.trim().to_string()
}

fn run_interactive() {
    print_banner();
    println!("{GREEN}欢迎入职纽约曼哈顿第一大道！你现在是新一任联合国秘书长！{RESET}");

    let sg = SecretaryGeneral::new("玩家秘书长");
    let mut sc = SecurityCouncil::standard_15_members();
    let mut ga = GeneralAssembly::new(81, create_sample_states());

    loop {
        println!("\n{CYAN}{BOLD}┌─────────────── 秘书长办公桌菜单 ───────────────┐{RESET}");
        println!("│  1. 🗳️  召集联合国大会（自定义议题 + 零成本执行） │");
        println!("│  2. 🔨 召集安理会会议（体验程序免否决 vs 五常否决）│");
        println!("│  3. 🚨 按下第99条红色紧急按钮                    │");
        println!("│  4. 🦃 尝试发起第108条修宪（取消一票否决权）      │");
        println!("│  5. 🕸️  推开托管理事会大厅的门看看                │");
        println!("│  6. ⚖️  向海牙国际法院提交咨询意见请求            │");
        println!("│  7. 🎤 疯狂发表“深切关切™”（当前计数：{}）        │", sg.total_concerns_expressed());
        println!("│  8. ⚡ 运行多线程“深切关切™”极限压测              │");
        println!("│  9. 📚 巡礼7大经典国际法公约（外空/海洋/日内瓦等） │");
        println!("│  0. 👋 宣布休会（Zero-Cost Exit）                 │");
        println!("{CYAN}{BOLD}└────────────────────────────────────────────────┘{RESET}");

        let choice = prompt_line("请选择操作 [0-9]: ");
        match choice.as_str() {
            "1" => {
                let topic = prompt_line("请输入联大提案标题（回车使用默认）: ");
                let title = if topic.is_empty() {
                    "呼吁全宇宙统一采用 Rust 编写星际条约".to_string()
                } else {
                    topic
                };
                let ballots = [
                    ("CN", GaVote::Yes),
                    ("FR", GaVote::Yes),
                    ("RU", GaVote::Abstain),
                    ("GB", GaVote::Yes),
                    ("US", GaVote::No),
                    ("BR", GaVote::Yes),
                    ("IT", GaVote::Yes),
                    ("HP", GaVote::Yes),
                    ("AT", GaVote::Yes),
                    ("AQ", GaVote::Yes),
                ];
                match ga.vote(title, QuestionType::Important, &ballots) {
                    Ok(res) => {
                        println!("{GREEN}✅ 联大决议 [{}] 通过！赞成 {} / 反对 {} / 弃权 {}{RESET}",
                            res.number, res.yes_votes, res.no_votes, res.abstentions);
                        for (_, err) in &res.disqualified_voters {
                            println!("   {YELLOW}↳ {err}{RESET}");
                        }
                        println!("   {}", res.enforce().moral_authority_message);
                    }
                    Err(e) => println!("{RED}{e}{RESET}"),
                }
            }
            "2" => {
                let topic = prompt_line("请输入安理会草案标题: ");
                let title = if topic.is_empty() {
                    "立即停止向公海倾倒未经 borrow check 的 C++ 遗留代码".to_string()
                } else {
                    topic
                };
                let mode = prompt_line("事项类型：1=实质事项(可被五常否决) / 2=程序事项(免疫否决) [1/2]: ");
                let kind = if mode == "2" {
                    MatterKind::Procedural
                } else {
                    MatterKind::Substantive
                };
                let veto_pick = prompt_line("哪位五常想拍否决键？(CN/FR/RU/GB/US，直接回车表示全体不否决): ");
                let veto_upper = veto_pick.to_uppercase();

                let mut ballots: Vec<(&str, CouncilVote)> = vec![
                    ("CN", CouncilVote::Yes),
                    ("FR", CouncilVote::Yes),
                    ("RU", CouncilVote::Yes),
                    ("GB", CouncilVote::Yes),
                    ("US", CouncilVote::Yes),
                    ("DZ", CouncilVote::Yes),
                    ("DK", CouncilVote::Yes),
                    ("GR", CouncilVote::Yes),
                    ("GY", CouncilVote::Yes),
                    ("PK", CouncilVote::Yes),
                    ("PA", CouncilVote::Yes),
                    ("KR", CouncilVote::Yes),
                    ("SL", CouncilVote::Yes),
                    ("SI", CouncilVote::Yes),
                    ("SO", CouncilVote::Yes),
                ];
                for (code, vote) in &mut ballots {
                    if *code == veto_upper {
                        *vote = CouncilVote::Veto("出于难以言明的战略考量，本国决定行使否决权！".to_string());
                    }
                }
                match sc.vote(title, kind, ChapterBasis::ChapterVII, &ballots) {
                    Ok(res) => {
                        println!("{GREEN}✅ 安理会决议 [{}] 通过！赞成 {} / 反对 {}{RESET}",
                            res.number, res.yes_votes, res.no_votes);
                        if res.issue_peacekeeping_mandate().is_some() {
                            println!("{CYAN}   🪖 已自动解锁第七章 PeacekeepingMandate 令牌！{RESET}");
                        }
                    }
                    Err(e) => println!("{RED}{e}{RESET}"),
                }
            }
            "3" => {
                let crisis = prompt_line("请输入需要动用第99条的重大危机: ");
                let crisis = if crisis.is_empty() { "全球咖啡豆断供危机".to_string() } else { crisis };
                println!("{RED}{}{RESET}", sg.invoke_article_99(&crisis).warning);
            }
            "4" => {
                let res = attempt_article_108_amendment(
                    ProposedAmendment::AbolishP5Veto,
                    98,
                    [
                        (P5::China, false),
                        (P5::France, false),
                        (P5::Russia, false),
                        (P5::UnitedKingdom, false),
                        (P5::UnitedStates, false),
                    ],
                );
                if let Err(e) = res {
                    println!("{RED}{e}{RESET}");
                }
            }
            "5" => {
                #[allow(deprecated)]
                {
                    let tc = un_charter_rs::organs::TrusteeshipCouncil::open_dusty_door();
                    println!("{}", tc.knock_on_door());
                }
            }
            "6" => {
                let q = prompt_line("请输入向国际法院咨询的法律问题: ");
                let q = if q.is_empty() { "在月球上挖矿算不算占领领土？".to_string() } else { q };
                let icj = InternationalCourtOfJustice::hague_peace_palace();
                if let IcjDecision::AdvisoryOpinion { opinion, .. } = icj.issue_advisory_opinion(&q) {
                    println!("{MAGENTA}⚖️ {opinion}{RESET}");
                }
            }
            "7" => {
                let topic = prompt_line("对什么事件表达深切关切？（回车默认）: ");
                let topic = if topic.is_empty() { "周一又要上班".to_string() } else { topic };
                println!("{CYAN}{}{RESET}", sg.express_deep_concern(&topic).statement);
            }
            "8" => run_benchmark(),
            "9" => run_treaties_showcase(),
            "0" => {
                println!("{GREEN}🕊️ 本次会议到此休会！愿世界和平，内存永不泄漏！{RESET}");
                break;
            }
            _ => println!("{YELLOW}无效选项，请重新输入 0-9。{RESET}"),
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("-h" | "--help") => print_help(),
        Some("-i" | "--interactive") => run_interactive(),
        Some("--treaties") => run_treaties_showcase(),
        Some("--bench") => run_benchmark(),
        Some("--demo") | None => run_demo(),
        Some(other) => {
            eprintln!("{RED}未知参数: {other}{RESET}\n");
            print_help();
            std::process::exit(1);
        }
    }
}
