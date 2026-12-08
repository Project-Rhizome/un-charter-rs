//! 《联合国宪章》Rust 版全条款自动化测试套件

use un_charter_rs::amendment::{
    AmendmentError, ProposedAmendment, attempt_article_108_amendment,
};
use un_charter_rs::general_assembly::{GaVote, GeneralAssembly, QuestionType};
use un_charter_rs::organs::{
    CommitteeNode, IcjDecision, InternationalCourtOfJustice, SecretaryGeneral,
};
use un_charter_rs::security_council::{
    ChapterBasis, ChapterVIIEscalation, CouncilVote, MatterKind, P5, SanctionKind,
    SecurityCouncil, SecurityCouncilError, invoke_article_51_self_defense,
};
use un_charter_rs::sovereignty::{
    ConcernLevel, MembershipStatus, SovereignState, SovereigntyError,
};

#[test]
fn article_2_prohibits_unilateral_force_and_domestic_interference() {
    let country_a = SovereignState::new("甲国", "AA", MembershipStatus::AdmittedMember, 1000);
    let country_b = SovereignState::new("乙国", "BB", MembershipStatus::AdmittedMember, 2000);

    assert!(matches!(
        country_a.attempt_unilateral_invasion(&country_b),
        Err(SovereigntyError::Article2Paragraph4Violation { .. })
    ));

    assert!(matches!(
        country_a.inspect_foreign_domestic_affairs(&country_b),
        Err(SovereigntyError::Article2Paragraph7DomesticInterference { .. })
    ));

    // 本国可以合法查看自己的内政
    assert!(country_a.inspect_foreign_domestic_affairs(&country_a).is_ok());
}

#[test]
fn article_18_and_19_general_assembly_voting_and_zero_cost_enforcement() {
    let mut debtor = SovereignState::new("老赖国", "DB", MembershipStatus::AdmittedMember, 500);
    debtor.dues_arrears_years = 2;

    let mut excused_debtor =
        SovereignState::new("受灾国", "FM", MembershipStatus::AdmittedMember, 500);
    excused_debtor.dues_arrears_years = 3;
    excused_debtor.force_majeure_excuse = true; // 第19条但书：不可抗力豁免

    let members = vec![
        SovereignState::new("A国", "AA", MembershipStatus::FoundingMember1945, 100),
        SovereignState::new("B国", "BB", MembershipStatus::AdmittedMember, 100),
        SovereignState::new("C国", "CC", MembershipStatus::AdmittedMember, 100),
        SovereignState::new("D国", "DD", MembershipStatus::AdmittedMember, 100),
        debtor,
        excused_debtor,
    ];

    let mut ga = GeneralAssembly::new(81, members);
    // 有效赞成：AA, BB, FM (3票)；有效反对：CC (1票)；DD 弃权不计入分母 -> 3/4 = 75% >= 2/3!
    // DB 因欠费2年被第19条拦截！
    let res = ga
        .vote(
            "关于全球统一使用空格而非Tab缩进的庄严声明",
            QuestionType::Important,
            &[
                ("AA", GaVote::Yes),
                ("BB", GaVote::Yes),
                ("CC", GaVote::No),
                ("DD", GaVote::Abstain),
                ("DB", GaVote::No),
                ("FM", GaVote::Yes),
            ],
        )
        .expect("应以 3:1 (75%) 通过重要问题");

    assert_eq!(res.yes_votes, 3);
    assert_eq!(res.no_votes, 1);
    assert_eq!(res.abstentions, 1);
    assert_eq!(res.disqualified_voters.len(), 1);
    assert!(matches!(
        res.disqualified_voters[0].1,
        SovereigntyError::Article19ArrearsSuspension { .. }
    ));

    // 零成本执行校验：实际强制力永远是 0！
    let report = res.enforce();
    assert_eq!(report.actual_enforcement_power, 0);
    assert_eq!(report.pdf_copies_printed, 6);
}

#[test]
fn article_27_procedural_is_immune_to_veto_but_substantive_is_not() {
    let mut sc = SecurityCouncil::standard_15_members();
    let all_yes_except_fr_veto = [
        ("CN", CouncilVote::Yes),
        ("FR", CouncilVote::Veto("我就是要否决！".to_string())),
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

    // 1. 程序事项：14:1 通过，五常无法否决！
    let proc_res = sc
        .vote(
            "将会议室空调调低两度",
            MatterKind::Procedural,
            ChapterBasis::ChapterVI,
            &all_yes_except_fr_veto,
        )
        .expect("程序事项免疫五常否决权");
    assert_eq!(proc_res.yes_votes, 14);
    assert_eq!(proc_res.no_votes, 1);
    assert!(proc_res.issue_peacekeeping_mandate().is_none());

    // 2. 实质事项：立刻被法国一票否决！
    let sub_res = sc.vote(
        "强制全球改喝美式咖啡",
        MatterKind::Substantive,
        ChapterBasis::ChapterVII,
        &all_yes_except_fr_veto,
    );
    assert!(matches!(
        sub_res,
        Err(SecurityCouncilError::Vetoed {
            by: P5::France,
            yes_votes: 14,
            ..
        })
    ));
}

#[test]
fn article_27_hyrums_law_p5_abstention_does_not_veto_and_chapter_vii_typestate() {
    let mut sc = SecurityCouncil::standard_15_members();
    let ballots = [
        ("CN", CouncilVote::Abstain),
        ("FR", CouncilVote::Yes),
        ("RU", CouncilVote::Abstain),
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
        ("SI", CouncilVote::Veto("借我按一下红按钮".to_string())),
        ("SO", CouncilVote::Yes),
    ];

    let res = sc
        .vote(
            "保护全球海底电缆",
            MatterKind::Substantive,
            ChapterBasis::ChapterVII,
            &ballots,
        )
        .expect("1946年惯例：五常弃权不构成否决，非常任否决仅视为普通反对票");

    assert_eq!(res.p5_abstentions_via_hyrums_law.len(), 2);
    assert_eq!(res.fake_veto_attempts.len(), 1);

    // 验证第七章 Typestate 管道：第39条 -> 第41条 -> 第42条 -> PeacekeepingMandate
    let stage39 = ChapterVIIEscalation::determine_threat(&res).unwrap();
    let stage41 = stage39.impose_article_41_sanctions(vec![SanctionKind::ArmsEmbargo]);
    let (_stage42, mandate) = stage41.escalate_to_article_42_force();

    let un_force = SovereignState::new("维和部队", "UN", MembershipStatus::FoundingMember1945, 0);
    let log = un_force.deploy_blue_helmets(&mandate, "公海");
    assert!(log.contains(&res.number));

    // 第51条自卫权
    let token = invoke_article_51_self_defense("防守国", "进攻国");
    assert!(un_force.exercise_article_51_defense(&token).contains("防守国"));
}

#[test]
fn other_organs_and_article_108_catch_22_deadlock() {
    // 经社理事会 Box 递归委员会
    let chain = CommitteeNode::spawn_bureaucracy_chain(5, "咖啡豆期货");
    assert_eq!(chain.depth(), 5);

    // 托管理事会：零托管领土
    #[allow(deprecated)]
    {
        let tc = un_charter_rs::organs::TrusteeshipCouncil::open_dusty_door();
        assert_eq!(tc.active_trust_territories(), 0);
    }

    // 国际法院：有五常撑腰则第94条执行受阻
    let icj = InternationalCourtOfJustice::hague_peace_palace();
    let decision = icj.adjudicate_and_enforce("海岛案", "小国", "有后台大国", true);
    assert!(matches!(
        decision,
        IcjDecision::ContentiousJudgment { enforced: false, .. }
    ));

    // 秘书长深切关切 & 外交关切等级递增
    let sg = SecretaryGeneral::new("测试秘书长");
    sg.express_deep_concern("测试危机");
    sg.express_deep_concern_blazingly_fast();
    assert_eq!(sg.total_concerns_expressed(), 2);

    let mut level = ConcernLevel::MildlyNoticing;
    for _ in 0..10 {
        level = level.escalate();
    }
    assert_eq!(level, ConcernLevel::FormingACommitteeToStudyFormingACommittee);

    // 第108条 Catch-22 修宪死锁
    let err = attempt_article_108_amendment(
        ProposedAmendment::AbolishP5Veto,
        99,
        [
            (P5::China, false),
            (P5::France, true),
            (P5::Russia, false),
            (P5::UnitedKingdom, true),
            (P5::UnitedStates, false),
        ],
    );
    assert!(matches!(
        err,
        Err(AmendmentError::TurkeysDoNotVoteForThanksgiving { .. })
    ));
}
