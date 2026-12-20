#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryDef {
    pub class_id: u8,
    pub slug: &'static str,
    pub name: &'static str,
}

const CANONICAL_CATEGORIES: [CategoryDef; 12] = [
    CategoryDef {
        class_id: 0,
        slug: "apparel",
        name: "Apparel",
    },
    CategoryDef {
        class_id: 1,
        slug: "footwear",
        name: "Footwear",
    },
    CategoryDef {
        class_id: 2,
        slug: "accessories",
        name: "Accessories",
    },
    CategoryDef {
        class_id: 3,
        slug: "electronics",
        name: "Electronics",
    },
    CategoryDef {
        class_id: 4,
        slug: "home-furniture",
        name: "Home & Furniture",
    },
    CategoryDef {
        class_id: 5,
        slug: "kitchen-dining",
        name: "Kitchen & Dining",
    },
    CategoryDef {
        class_id: 6,
        slug: "grocery-beverages",
        name: "Grocery & Beverages",
    },
    CategoryDef {
        class_id: 7,
        slug: "beauty-personal-care",
        name: "Beauty & Personal Care",
    },
    CategoryDef {
        class_id: 8,
        slug: "bags-luggage",
        name: "Bags & Luggage",
    },
    CategoryDef {
        class_id: 9,
        slug: "sports-outdoors",
        name: "Sports & Outdoors",
    },
    CategoryDef {
        class_id: 10,
        slug: "books-stationery",
        name: "Books & Stationery",
    },
    CategoryDef {
        class_id: 11,
        slug: "toys-baby",
        name: "Toys & Baby",
    },
];

pub fn canonical_categories() -> &'static [CategoryDef; 12] {
    return &CANONICAL_CATEGORIES;
}

pub fn category_by_slug(slug: &str) -> Option<CategoryDef> {
    let normalized = slug.trim().to_ascii_lowercase();
    return CANONICAL_CATEGORIES
        .into_iter()
        .find(|item| return item.slug == normalized);
}

pub fn category_by_id(class_id: u8) -> Option<CategoryDef> {
    return CANONICAL_CATEGORIES.get(class_id as usize).copied();
}

pub fn map_abo_product_type(product_type: &str) -> Option<&'static str> {
    let pt = product_type.trim().to_ascii_uppercase();
    if pt.is_empty() {
        return None;
    }

    let exact = match pt.as_str() {
        "SHIRT" | "DRESS" | "PANTS" | "SHORTS" | "SWEATER" | "COAT" | "JACKET" | "BLAZER"
        | "SKIRT" | "UNDERPANTS" | "BRA" | "SOCKS" | "SOCKSHOSIERY" | "SLEEPWEAR" | "SWIMWEAR"
        | "APPAREL" | "OUTERWEAR" | "SUIT" | "TUNIC" | "PAJAMAS" | "ROBE" => Some("apparel"),
        "SHOES" | "BOOT" | "SANDAL" | "TECHNICAL_SPORT_SHOE" | "SLIPPER" | "FOOTWEAR" => {
            Some("footwear")
        }
        "WATCH"
        | "SUNGLASSES"
        | "EYEGLASS_FRAME"
        | "FINERING"
        | "FINEEARRING"
        | "FINENECKLACEBRACELETANKLET"
        | "FASHIONEARRING"
        | "FASHIONNECKLACEBRACELETANKLET"
        | "FASHIONRING"
        | "HAT"
        | "BELT"
        | "SCARF"
        | "NECKTIE"
        | "WALLET"
        | "JEWELRY" => Some("accessories"),
        "CELLULAR_PHONE_CASE"
        | "HEADPHONES"
        | "SPEAKERS"
        | "ELECTRONIC_CABLE"
        | "BATTERY"
        | "POWER_BANK"
        | "COMPUTER_ADD_ON"
        | "KEYBOARDS"
        | "INPUT_MOUSE"
        | "MONITOR"
        | "FLASH_MEMORY"
        | "CHARGING_ADAPTER"
        | "SCREEN_PROTECTOR"
        | "CONSUMER_ELECTRONICS"
        | "CAMERA_OTHER_ACCESSORIES" => Some("electronics"),
        "CHAIR"
        | "TABLE"
        | "DESK"
        | "SOFA"
        | "BED"
        | "BED_FRAME"
        | "MATTRESS"
        | "CABINET"
        | "SHELF"
        | "OTTOMAN"
        | "BENCH"
        | "STOOL_SEATING"
        | "RUG"
        | "LAMP"
        | "LIGHT_FIXTURE"
        | "LIGHT_BULB"
        | "PILLOW"
        | "BLANKET"
        | "HOME_BED_AND_BATH"
        | "HOME_FURNITURE_AND_DECOR"
        | "HOME_LIGHTING_AND_LAMPS"
        | "CURTAIN"
        | "CLOCK"
        | "MIRROR"
        | "WALL_ART"
        | "PICTURE_FRAME"
        | "STORAGE_BOX"
        | "HOME" => Some("home-furniture"),
        "KITCHEN"
        | "DRINKING_CUP"
        | "DISHWARE_BOWL"
        | "DISHWARE_PLATE"
        | "COOKWARE"
        | "SAUTE_FRY_PAN"
        | "COOKING_POT"
        | "BAKEWARE"
        | "FLATWARE"
        | "CUTTING_BOARD"
        | "FOOD_STORAGE_CONTAINER"
        | "KITCHEN_KNIFE"
        | "COFFEE_MAKER"
        | "WATER_BOTTLE" => Some("kitchen-dining"),
        "GROCERY"
        | "COFFEE"
        | "TEA"
        | "SNACK_FOOD_BAR"
        | "SNACK_CHIP_AND_CRISP"
        | "NUTS"
        | "CANDY"
        | "CHOCOLATE_CANDY"
        | "COOKIE"
        | "HERB"
        | "CULINARY_SALT"
        | "SAUCE"
        | "BEVERAGE"
        | "FRUIT"
        | "CEREAL"
        | "DRINK_FLAVORED" => Some("grocery-beverages"),
        "BEAUTY"
        | "SKIN_MOISTURIZER"
        | "SKIN_CLEANING_AGENT"
        | "SHAMPOO"
        | "HAIR_STYLING_AGENT"
        | "HEALTH_PERSONAL_CARE"
        | "VITAMIN"
        | "HERBAL_SUPPLEMENT"
        | "DIETARY_SUPPLEMENT"
        | "PERSONAL_CARE_APPLIANCE"
        | "COSMETIC_BRUSH"
        | "SUNSCREEN"
        | "DEODORANT" => Some("beauty-personal-care"),
        "BACKPACK"
        | "HANDBAG"
        | "SUITCASE"
        | "LUGGAGE"
        | "DUFFEL_BAG"
        | "TOTE_BAG"
        | "MESSENGER_BAG"
        | "PORTABLE_ELECTRONIC_DEVICE_COVER" => Some("bags-luggage"),
        "SPORTING_GOODS"
        | "OUTDOOR_RECREATION_PRODUCT"
        | "EXERCISE_MAT"
        | "FITNESS_BENCH"
        | "TENT"
        | "SLEEPING_BAG"
        | "BICYCLE" => Some("sports-outdoors"),
        "OFFICE_PRODUCTS" | "WRITING_INSTRUMENT" | "BLANK_BOOK" | "PAPER_PRODUCT" | "ABIS_BOOK"
        | "BOOK" | "STATIONERY" | "FILE_FOLDER" => Some("books-stationery"),
        "TOYS_AND_GAMES" | "TOY_FIGURE" | "BOARD_GAME" | "PUZZLES" | "BABY_PRODUCT"
        | "STROLLER" | "DIAPER" | "PLUSH_TOY" => Some("toys-baby"),
        _ => None,
    };

    if exact.is_some() {
        return exact;
    }

    let rules: [(&[&str], &str); 12] = [
        (
            &["SHOE", "BOOT", "SANDAL", "SLIPPER", "SNEAKER", "FOOTWEAR"],
            "footwear",
        ),
        (
            &[
                "SHIRT", "DRESS", "PANT", "JEAN", "COAT", "JACKET", "SWEATER", "SOCK", "APPAREL",
                "CLOTH", "VEST", "SKIRT", "HOODIE", "SHORTS",
            ],
            "apparel",
        ),
        (
            &[
                "WATCH", "RING", "EARRING", "NECKLACE", "BRACELET", "JEWEL", "GLASSES", "BELT",
                "HAT", "SCARF", "WALLET", "CAP",
            ],
            "accessories",
        ),
        (
            &[
                "PHONE",
                "CABLE",
                "HEADPHONE",
                "SPEAKER",
                "CHARGER",
                "COMPUTER",
                "ELECTRONIC",
                "CAMERA",
                "BATTERY",
                "AUDIO",
                "MOUSE",
                "KEYBOARD",
            ],
            "electronics",
        ),
        (
            &[
                "CHAIR",
                "TABLE",
                "DESK",
                "SOFA",
                "BED",
                "MATTRESS",
                "CABINET",
                "SHELF",
                "LAMP",
                "LIGHT",
                "RUG",
                "PILLOW",
                "FURNITURE",
                "CURTAIN",
                "DECOR",
            ],
            "home-furniture",
        ),
        (
            &[
                "KITCHEN", "COOK", "PAN", "POT", "BOWL", "PLATE", "CUP", "MUG", "DISH", "BAKE",
                "CUTLERY", "FLATWARE", "UTENSIL", "THERMOS", "BOTTLE",
            ],
            "kitchen-dining",
        ),
        (
            &[
                "GROCERY",
                "FOOD",
                "COFFEE",
                "TEA",
                "SNACK",
                "CANDY",
                "CHOCOLATE",
                "SPICE",
                "SAUCE",
                "DRINK",
                "BEVERAGE",
                "NUT",
                "COOKIE",
                "OIL",
            ],
            "grocery-beverages",
        ),
        (
            &[
                "BEAUTY",
                "SKIN",
                "HAIR",
                "SHAMPOO",
                "LOTION",
                "CREAM",
                "COSMETIC",
                "HEALTH",
                "VITAMIN",
                "SUPPLEMENT",
                "SOAP",
                "TOOTH",
            ],
            "beauty-personal-care",
        ),
        (
            &[
                "BAG",
                "LUGGAGE",
                "SUITCASE",
                "BACKPACK",
                "PURSE",
                "TOTE",
                "POUCH",
                "BRIEFCASE",
            ],
            "bags-luggage",
        ),
        (
            &[
                "SPORT", "FITNESS", "OUTDOOR", "CAMP", "YOGA", "BIKE", "CYCLE", "DUMBBELL", "GYM",
                "SWIM", "GOLF", "TENNIS",
            ],
            "sports-outdoors",
        ),
        (
            &[
                "OFFICE",
                "PAPER",
                "PEN",
                "PENCIL",
                "NOTEBOOK",
                "BOOK",
                "BINDER",
                "FOLDER",
                "STATIONERY",
                "DESK_PAD",
            ],
            "books-stationery",
        ),
        (
            &[
                "TOY", "GAME", "PUZZLE", "BABY", "INFANT", "DIAPER", "STROLLER", "DOLL", "PLUSH",
            ],
            "toys-baby",
        ),
    ];

    for (keywords, slug) in rules {
        for keyword in keywords {
            if pt.contains(keyword) {
                return Some(slug);
            }
        }
    }

    return None;
}

pub fn strip_brand_tokens(
    title: &str,
    brand_prefixes: &[String],
    item_brand: Option<&str>,
) -> String {
    let mut cleaned = title.trim().to_string();
    let mut candidates: Vec<String> = brand_prefixes.to_vec();
    if let Some(brand) = item_brand {
        let trimmed = brand.trim();
        if !trimmed.is_empty() {
            candidates.push(trimmed.to_string());
        }
    }
    candidates.sort_by_key(|item| return std::cmp::Reverse(item.len()));

    for prefix in candidates {
        let lower_cleaned = cleaned.to_ascii_lowercase();
        let lower_prefix = prefix.to_ascii_lowercase();
        if lower_cleaned.starts_with(&lower_prefix) {
            let remainder = cleaned[prefix.len()..].trim_start_matches([' ', '-', ':', '|', ',']);
            if !remainder.is_empty() {
                cleaned = remainder.to_string();
            }
        }
    }

    let collapsed = cleaned.split_whitespace().collect::<Vec<&str>>().join(" ");
    if collapsed.chars().count() > 255 {
        return collapsed.chars().take(255).collect();
    }
    return collapsed;
}
