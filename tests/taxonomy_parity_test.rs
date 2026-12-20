use std::path::Path;

use kinetix_simulator::config::AboPricingConfig;
use kinetix_simulator::domain::taxonomy::{
    canonical_categories, map_abo_product_type, strip_brand_tokens,
};

#[test]
fn canonical_taxonomy_matches_insight_twelve_classes() {
    let expected: [(u8, &str); 12] = [
        (0, "apparel"),
        (1, "footwear"),
        (2, "accessories"),
        (3, "electronics"),
        (4, "home-furniture"),
        (5, "kitchen-dining"),
        (6, "grocery-beverages"),
        (7, "beauty-personal-care"),
        (8, "bags-luggage"),
        (9, "sports-outdoors"),
        (10, "books-stationery"),
        (11, "toys-baby"),
    ];
    let actual = canonical_categories();
    assert_eq!(actual.len(), expected.len());
    for (idx, (id, slug)) in expected.iter().enumerate() {
        assert_eq!(actual[idx].class_id, *id);
        assert_eq!(actual[idx].slug, *slug);
    }
}

#[test]
fn abo_mapping_and_brand_stripping_obey_os_d5_and_os_d6() {
    let pricing = AboPricingConfig::from_path(Path::new("config/abo_pricing_2026_12.toml"))
        .expect("dated pricing config must validate");
    assert_eq!(pricing.metadata.currency, "IDR");
    assert_eq!(pricing.categories.len(), 12);

    assert_eq!(
        map_abo_product_type("CELLULAR_PHONE_CASE"),
        Some("electronics")
    );
    assert_eq!(
        map_abo_product_type("TECHNICAL_SPORT_SHOE"),
        Some("footwear")
    );
    assert_eq!(
        map_abo_product_type("SAUTE_FRY_PAN"),
        Some("kitchen-dining")
    );
    assert_eq!(
        map_abo_product_type("CUSTOM_CAMPING_STOVE"),
        Some("sports-outdoors")
    );
    assert_eq!(map_abo_product_type("UNRELATED_AIRCRAFT_PART"), None);

    let stripped = strip_brand_tokens(
        "Amazon Basics - Insulated Stainless Water Bottle 750ml",
        &pricing.metadata.strip_brand_prefixes,
        Some("Amazon Basics"),
    );
    assert_eq!(stripped, "Insulated Stainless Water Bottle 750ml");

    let stripped_stone = strip_brand_tokens(
        "Stone & Beam Contemporary Dining Chair",
        &pricing.metadata.strip_brand_prefixes,
        Some("Stone & Beam"),
    );
    assert_eq!(stripped_stone, "Contemporary Dining Chair");
}
