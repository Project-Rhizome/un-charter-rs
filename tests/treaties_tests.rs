//! 7大经典国际法公约全覆盖自动化测试

use un_charter_rs::treaties::antarctic::{
    AntarcticActivity, AntarcticError, FrozenTerritorialClaim, approve_antarctic_expedition,
};
use un_charter_rs::treaties::geneva::{
    GenevaViolation, MedkitIconStyle, MilitaryRadar, PrisonerOfWar, audit_indie_game_medkit,
    validate_target,
};
use un_charter_rs::treaties::outer_space::{
    CelestialBody, OrbitalPayload, SpaceLawError, authorize_orbital_launch,
    calculate_space_debris_liability, claim_celestial_sovereignty,
};
use un_charter_rs::treaties::paris_climate::{
    ParisNdcPledge, TreatySubject, ValidTreaty, VcltError,
};
use un_charter_rs::treaties::udhr::{EarthCitizen, HumanRights, HumanRightsError};
use un_charter_rs::treaties::unclos::{
    FeatureClassification, MaritimeZone, arrest_high_seas_pirates,
    check_submarine_innocent_passage, classify_maritime_zone, classify_ocean_feature,
};
use un_charter_rs::treaties::vienna_diplomatic::{
    Diplomat, DiplomaticBag, Embassy, ViennaDiplomaticError,
};

#[test]
fn udhr_blanket_rights_and_anti_overwork() {
    let citizen = EarthCitizen {
        full_name: "小明".to_string(),
        favorite_editor: "VS Code".to_string(),
    };
    assert!(citizen.article_1_born_free_and_equal());
    assert!(citizen.article_24_check_work_life_balance(40).is_ok());
    assert!(matches!(
        citizen.article_24_check_work_life_balance(72),
        Err(HumanRightsError::Article24OverworkViolation { weekly_hours: 72, .. })
    ));
}

#[test]
fn vienna_diplomatic_bag_embassy_immunity_and_png() {
    let bag = DiplomaticBag::seal("某国", "SEAL-42", vec![1, 2, 3]);
    assert!(matches!(
        bag.customs_xray_inspect(),
        Err(ViennaDiplomaticError::Article27DoNotInspectDiplomaticBag { .. })
    ));
    assert_eq!(bag.open_at_home_embassy("SEAL-42"), Some(vec![1, 2, 3]));

    let embassy = Embassy::new("某国", "维也纳", "档案室");
    assert!(matches!(
        embassy.host_police_enter_without_consent(),
        Err(ViennaDiplomaticError::Article22InviolablePremises { .. })
    ));
    let consent = embassy.grant_consent();
    assert_eq!(*embassy.enter_with_consent(&consent), "档案室");

    let mut diplomat = Diplomat::new("特使", "某国");
    diplomat.receive_parking_ticket();
    assert_eq!(diplomat.unpaid_parking_tickets, 1);
    let order = diplomat.declare_persona_non_grata();
    assert_eq!(order.departure_deadline_hours, 48);
}

#[test]
fn geneva_pow_and_indie_game_red_cross() {
    let radar = MilitaryRadar {
        callsign: "R-1".to_string(),
    };
    assert!(validate_target(&radar).contains("R-1"));

    let pow = PrisonerOfWar::new("张三", "中尉", "1999-01-01", "ID-001", "机密");
    assert_eq!(
        pow.interrogate_under_article_17(),
        ("张三", "中尉", "1999-01-01", "ID-001")
    );

    assert!(matches!(
        audit_indie_game_medkit("像素危机", MedkitIconStyle::RedCrossOnWhite),
        Err(GenevaViolation::Article53RedCrossMisuseInIndieGame { .. })
    ));
    assert!(audit_indie_game_medkit("像素危机", MedkitIconStyle::GreenCrossOnWhite).is_ok());
}

#[test]
fn unclos_zones_submarines_rocks_and_pirates() {
    assert_eq!(classify_maritime_zone(10.0), MaritimeZone::TerritorialSea);
    assert_eq!(classify_maritime_zone(20.0), MaritimeZone::ContiguousZoneAndEez);
    assert_eq!(classify_maritime_zone(150.0), MaritimeZone::ExclusiveEconomicZone);
    assert_eq!(classify_maritime_zone(250.0), MaritimeZone::HighSeas);

    assert!(check_submarine_innocent_passage(6.0, false, true).is_err());
    assert!(check_submarine_innocent_passage(6.0, true, true).is_ok());

    assert_eq!(
        classify_ocean_feature(true, true, false, false),
        FeatureClassification::RockOnly12NmTerritorialSea
    );
    assert_eq!(
        classify_ocean_feature(true, true, true, true),
        FeatureClassification::FullIslandWith200NmEez
    );
    assert_eq!(
        classify_ocean_feature(false, true, true, true),
        FeatureClassification::ArtificialIsland500mSafetyZoneOnly
    );

    assert!(arrest_high_seas_pirates("护航舰", "海盗船", 220.0).is_ok());
    assert!(arrest_high_seas_pirates("护航舰", "海盗船", 5.0).is_err());
}

#[test]
fn outer_space_vclt_paris_and_antarctic() {
    assert!(matches!(
        claim_celestial_sovereignty("地球土豪", CelestialBody::Moon),
        Err(SpaceLawError::ArticleIINonAppropriation { .. })
    ));
    assert!(matches!(
        authorize_orbital_launch("反派", OrbitalPayload::NuclearWeapon),
        Err(SpaceLawError::ArticleIVNoWmdInOrbit { .. })
    ));
    assert!(authorize_orbital_launch("科研局", OrbitalPayload::SpaceTelescope).is_ok());
    assert!(calculate_space_debris_liability("A国", "B国", "牛棚", 50000).contains("50000"));

    assert!(matches!(
        ValidTreaty::ratify("坏条约", vec!["A".into()], TreatySubject::SecretAggressionPact),
        Err(VcltError::Article53JusCogensVoidAbInitio { .. })
    ));
    let good = ValidTreaty::ratify("免签条约", vec!["A".into(), "B".into()], TreatySubject::MutualVisaExemption).unwrap();
    assert!(good.enforce_pacta_sunt_servanda().contains("Pacta Sunt Servanda"));

    let mut ndc = ParisNdcPledge::submit("某国", 2050);
    ndc.initiate_article_28_withdrawal();
    assert_eq!(ndc.withdrawal_notice_months_left, Some(12));

    assert!(matches!(
        approve_antarctic_expedition("军事队", AntarcticActivity::MilitaryBaseConstruction),
        Err(AntarcticError::ArticleINoMilitaryActivity)
    ));
    assert!(approve_antarctic_expedition("科考队", AntarcticActivity::PenguinPopulationCensus).is_ok());
    let claim = FrozenTerritorialClaim::freeze("某国", "冰原A");
    assert!(matches!(
        claim.expand_claim(),
        Err(AntarcticError::ArticleIVClaimsAreFrozen { .. })
    ));
}
