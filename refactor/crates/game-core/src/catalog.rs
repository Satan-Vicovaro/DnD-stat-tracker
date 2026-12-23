use crate::items::{
    ActionCard, ArmorTier, ConsumableEffect, ConsumableSpec, ContainerKind, ContainerSpec,
    ItemCategory, ItemPrice, ItemTemplate,
};

struct ActionRow<'a> {
    card: i32,
    name: &'a str,
    cost: f64,
    range: &'a str,
    hit: &'a str,
    dmg: &'a str,
    targets: &'a str,
    turn: &'a str,
    desc: &'a str,
}

fn act(row: ActionRow<'_>) -> ActionCard {
    ActionCard {
        card_value: row.card,
        action_name: row.name.to_string(),
        action_cost: row.cost,
        range: row.range.to_string(),
        hit_roll: row.hit.to_string(),
        damage_roll: row.dmg.to_string(),
        targets: row.targets.to_string(),
        turn_execution: row.turn.to_string(),
        description: row.desc.to_string(),
    }
}

fn weapon(
    id: &str,
    name: &str,
    category: ItemCategory,
    price: ItemPrice,
    space_taken: f64,
    actions: Vec<ActionCard>,
) -> ItemTemplate {
    ItemTemplate {
        id: id.to_string(),
        name: name.to_string(),
        category,
        description: String::new(),
        space_taken,
        price,
        action_cost_note: String::new(),
        modifiers: Vec::new(),
        actions,
        armor_tier: None,
        container: None,
        consumable: None,
        magic_capacity: None,
        supports_pockets: false,
        is_repair_kit: false,
    }
}

fn ammo(
    id: &str,
    name: &str,
    silver: u32,
    space_taken: f64,
    description: &str,
    hit_mod: &str,
    dmg_mod: &str,
) -> ItemTemplate {
    let actions = if hit_mod.is_empty() && dmg_mod.is_empty() {
        Vec::new()
    } else {
        vec![ActionCard {
            card_value: 0,
            action_name: "Efekt amunicji".to_string(),
            action_cost: 0.0,
            range: String::new(),
            hit_roll: hit_mod.to_string(),
            damage_roll: dmg_mod.to_string(),
            targets: String::new(),
            turn_execution: String::new(),
            description: String::new(),
        }]
    };
    ItemTemplate {
        id: id.to_string(),
        name: name.to_string(),
        category: ItemCategory::Ammo,
        description: description.to_string(),
        space_taken,
        price: ItemPrice::FixedSilver { silver },
        action_cost_note: String::new(),
        modifiers: Vec::new(),
        actions,
        armor_tier: None,
        container: None,
        consumable: None,
        magic_capacity: None,
        supports_pockets: false,
        is_repair_kit: false,
    }
}

fn armor_item(
    id: &str,
    name: &str,
    tier: ArmorTier,
    price: ItemPrice,
    description: &str,
) -> ItemTemplate {
    ItemTemplate {
        id: id.to_string(),
        name: name.to_string(),
        category: ItemCategory::Armor,
        description: description.to_string(),
        // Carry weight when unequipped (1 armor slot when worn in `Worn` per ADR-007)
        space_taken: 4.0,
        price,
        action_cost_note: String::new(),
        modifiers: Vec::new(),
        actions: Vec::new(),
        armor_tier: Some(tier),
        container: None,
        consumable: None,
        magic_capacity: None,
        supports_pockets: false,
        is_repair_kit: false,
    }
}

fn clothing(id: &str, name: &str, approx_silver: u32, description: &str) -> ItemTemplate {
    ItemTemplate {
        id: id.to_string(),
        name: name.to_string(),
        category: ItemCategory::Clothing,
        description: description.to_string(),
        space_taken: 0.5,
        price: ItemPrice::ApproxSilver {
            silver: approx_silver,
        },
        action_cost_note: String::new(),
        modifiers: Vec::new(),
        actions: Vec::new(),
        armor_tier: None,
        container: None,
        consumable: None,
        magic_capacity: None,
        supports_pockets: true,
        is_repair_kit: false,
    }
}

fn container_item(
    id: &str,
    name: &str,
    price: ItemPrice,
    space_taken: f64,
    kind: ContainerKind,
    bonus_space: f64,
    description: &str,
) -> ItemTemplate {
    ItemTemplate {
        id: id.to_string(),
        name: name.to_string(),
        category: ItemCategory::Container,
        description: description.to_string(),
        space_taken,
        price,
        action_cost_note: String::new(),
        modifiers: Vec::new(),
        actions: Vec::new(),
        armor_tier: None,
        container: Some(ContainerSpec { kind, bonus_space }),
        consumable: None,
        magic_capacity: None,
        supports_pockets: false,
        is_repair_kit: false,
    }
}

struct ConsumableRow<'a> {
    id: &'a str,
    name: &'a str,
    category: ItemCategory,
    price: ItemPrice,
    space_taken: f64,
    action_cost_note: &'a str,
    description: &'a str,
    effect: ConsumableEffect,
}

fn consumable_item(row: ConsumableRow<'_>) -> ItemTemplate {
    ItemTemplate {
        id: row.id.to_string(),
        name: row.name.to_string(),
        category: row.category,
        description: row.description.to_string(),
        space_taken: row.space_taken,
        price: row.price,
        action_cost_note: row.action_cost_note.to_string(),
        modifiers: Vec::new(),
        actions: Vec::new(),
        armor_tier: None,
        container: None,
        consumable: Some(ConsumableSpec {
            effect: row.effect,
            max_uses: 1,
        }),
        magic_capacity: None,
        supports_pockets: false,
        is_repair_kit: false,
    }
}

fn magic_stone(
    id: &str,
    name: &str,
    approx_silver: u32,
    space_taken: f64,
    capacity: u32,
) -> ItemTemplate {
    ItemTemplate {
        id: id.to_string(),
        name: name.to_string(),
        category: ItemCategory::MagicStone,
        description: format!("Posiada {capacity} miejsca magicznego"),
        space_taken,
        price: ItemPrice::ApproxSilver {
            silver: approx_silver,
        },
        action_cost_note: String::new(),
        modifiers: Vec::new(),
        actions: Vec::new(),
        armor_tier: None,
        container: None,
        consumable: None,
        magic_capacity: Some(capacity),
        supports_pockets: false,
        is_repair_kit: false,
    }
}

/// Build the default mutable shop catalog (59 cleaned-up items across 5 tabs / 11 subcategories).
pub fn default_shop_catalog() -> Vec<ItemTemplate> {
    let mut items = Vec::with_capacity(60);
    items.extend(melee_weapons());
    items.extend(ranged_weapons());
    items.extend(ammunition());
    items.extend(shields());
    items.extend(armors());
    items.extend(gear_and_consumables());
    items
}

fn melee_weapons() -> Vec<ItemTemplate> {
    use ItemCategory::Melee;
    vec![
        weapon(
            "melee-rece",
            "Ręce",
            Melee,
            ItemPrice::Free,
            0.0,
            vec![
                act(ActionRow { card: 0, name: "Prosty", cost: 0.5, range: "Mele", hit: "d20+dex", dmg: "str", targets: "1", turn: "Gracza", desc: "Zwykły, chamski atak" }),
                act(ActionRow { card: 3, name: "Sierpowy", cost: 0.5, range: "Mele", hit: "d20+dex", dmg: "str+dex", targets: "1", turn: "Gracza", desc: "Twój dex wlicza się do wyrzuconej kostki na trafienie (np. 17+3dex = kryt)" }),
                act(ActionRow { card: 8, name: "Kontra", cost: 0.5, range: "Mele", hit: "zawsze", dmg: "str", targets: "1", turn: "Wroga", desc: "Zniwecz" }),
                act(ActionRow { card: 10, name: "Łokieto", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "str", targets: "1", turn: "Gracza/Sojusznika", desc: "Odepchnij wroga 5ft w wybranym kierunku (save: d20+str>13+str) || Advantage na kolejny atak w cel tego ataku" }),
            ],
        ),
        weapon(
            "melee-topor",
            "Topór",
            Melee,
            ItemPrice::FixedSilver { silver: 6 },
            10.0,
            vec![
                act(ActionRow { card: 0, name: "Cios", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d6+str", targets: "1", turn: "Gracza", desc: "Niszczysz drewnianą tarczę wroga || Dezaktywujesz do końca tury inne tarcze" }),
                act(ActionRow { card: 5, name: "Ogłuszacz", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d8+str", targets: "1", turn: "Gracza/Wroga", desc: "Wróg twojego rozmiaru traci cały ruch || Cel tego ataku otrzymuje -4 do rzutów wszystkimi kostkami (save: d20+str>13+str)" }),
                act(ActionRow { card: 10, name: "Rąbanie", cost: 1.5, range: "Mele", hit: "d12+2xdex", dmg: "d6+str", targets: "4", turn: "Gracza", desc: "Otrzymujesz 10ft ruchu (tylko raz)" }),
            ],
        ),
        weapon(
            "melee-miecz",
            "Miecz",
            Melee,
            ItemPrice::FixedSilver { silver: 15 },
            7.5,
            vec![
                act(ActionRow { card: 0, name: "Cięcie", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d6+1/2(dex+str)", targets: "1", turn: "Gracza/Sojusznika", desc: "Zwykły atak" }),
                act(ActionRow { card: 2, name: "Blok", cost: 0.5, range: "Mele", hit: "X", dmg: "X", targets: "1", turn: "Wroga", desc: "Zniwecz jedną akcję przeciwnika" }),
                act(ActionRow { card: 5, name: "Cios w plecy", cost: 0.0, range: "Mele", hit: "d20+dex", dmg: "d6+1/2(dex+str)", targets: "1", turn: "Sojusznika", desc: "Zaatakuj sąsiadującego przeciwnika, po ataku sojusznika" }),
                act(ActionRow { card: 7, name: "Pchnięcie", cost: 1.0, range: "5ft", hit: "d20+2xdex", dmg: "d8+1/2(dex+str)", targets: "1", turn: "Gracza/Sojusznika", desc: "Doskakujesz 5ft a następnie wykonujesz atak" }),
                act(ActionRow { card: 10, name: "Rozbrojenie", cost: 1.0, range: "Mele", hit: "X", dmg: "X", targets: "1", turn: "Sojusznika/Wroga", desc: "Zniwecz jedną akcję przeciwnika || Rozbrój wroga (save: d20+dex>d20+dex wroga)" }),
            ],
        ),
        weapon(
            "melee-buzdygan",
            "Buzdygan",
            Melee,
            ItemPrice::FixedSilver { silver: 5 },
            7.5,
            vec![
                act(ActionRow { card: 0, name: "Cios", cost: 1.0, range: "Mele", hit: "d20-2+dex", dmg: "2xstr", targets: "1", turn: "Gracza", desc: "Advantage na kolejny atak przeciwko trafionemu przeciwnikowi o mniejszym str od ciebie" }),
                act(ActionRow { card: 5, name: "Obuch", cost: 1.0, range: "Mele", hit: "d20-4+dex", dmg: "3xstr", targets: "1", turn: "Gracza", desc: "Odbierz turę przeciwnikowi o str mniejszym od ciebie" }),
                act(ActionRow { card: 10, name: "Łamacz", cost: 1.0, range: "Mele", hit: "d20-6+dex", dmg: "4xstr", targets: "1", turn: "Gracza", desc: "Advantage na wszystkie ataki przeciwko trafionemu przeciwnikowi o mniejszym str od ciebie || Jeżeli nie trafisz, przeciwnik zostaje trafiony \"Ciosem\"" }),
            ],
        ),
        weapon(
            "melee-wlocznia",
            "Włócznia",
            Melee,
            ItemPrice::FixedSilver { silver: 5 },
            10.0,
            vec![
                act(ActionRow { card: 0, name: "Pchnięcia", cost: 2.0, range: "5ft", hit: "d20+dex", dmg: "d4+str", targets: "3", turn: "Gracza/Wroga", desc: "W trakcie swojej tury możesz wykonać tylko jeden atak || Możesz wykonać tylko jeden atak na przeciwnika pozostającego w twojej strefie kontroli || Odpychasz wroga o 5ft (d20+str>13+str)" }),
                act(ActionRow { card: 5, name: "Ściana włóczni", cost: 1.0, range: "5ft", hit: "d20+dex", dmg: "d4+str", targets: "3", turn: "Sojusznika", desc: "Aktywuj \"Pchnięcia\" po tym jak twój sojusznik aktywuje \"Pchnięcia\"" }),
                act(ActionRow { card: 10, name: "Przygotowanie", cost: 0.0, range: "", hit: "", dmg: "", targets: "", turn: "Gracza", desc: "Wszystkie pchnięcia do końca następnej tury zadają d4+2xstr" }),
            ],
        ),
        weapon(
            "melee-miecz-dlugi",
            "Miecz długi",
            Melee,
            ItemPrice::FixedSilver { silver: 25 },
            10.0,
            vec![
                act(ActionRow { card: 0, name: "Cięcie", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d6+dex+str", targets: "1", turn: "Gracza", desc: "Nie możesz używać innej broni jednoręcznej || Zadaje 50% dmg potworom (jeśli rzut poniżej 16)" }),
                act(ActionRow { card: 5, name: "Kontry", cost: 1.0, range: "Mele", hit: "", dmg: "", targets: "", turn: "Wroga", desc: "Gdy przeciwnik nie trafi ataku wymierzonego w ciebie lub gdy zablokujesz atak przeciwnika, użyj \"Cięcia\" na przeciwniku" }),
                act(ActionRow { card: 10, name: "Ścięcie", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "2d6+dex+str", targets: "1", turn: "Gracza", desc: "Rzuć d4, w przypadku, gdy wyrzucisz 4, zabij przeciwnika swojego rozmiaru lub zadaj 3xdmg przeciwnikowi większemu od siebie" }),
            ],
        ),
        weapon(
            "melee-topor-dwureczny",
            "Topór dwuręczny",
            Melee,
            ItemPrice::FixedSilver { silver: 45 },
            20.0,
            vec![
                act(ActionRow { card: 0, name: "Ścięcie", cost: 2.0, range: "Mele", hit: "d20+dex", dmg: "d12+2xstr", targets: "1", turn: "Gracza", desc: "Jeżeli po zadaniu obrażeń przeciwnikowi zostanie mu mniej niż 8 życia, zostaje zabity || Niszczysz drewnianą tarczę wroga || Dezaktywujesz do końca tury inne tarcze" }),
                act(ActionRow { card: 5, name: "Siekacz", cost: 3.0, range: "Mele", hit: "d12+2xdex", dmg: "d6+2str", targets: "sąsiedzi", turn: "Gracza", desc: "Jeżeli po zadaniu obrażeń przeciwnikowi zostanie mu mniej niż 6 życia, zostaje zabity" }),
                act(ActionRow { card: 10, name: "Gilotyna", cost: 2.0, range: "5ft", hit: "d20+dex", dmg: "d12+2xstr", targets: "1", turn: "Gracza", desc: "Ataku nie można zablokować || Jeżeli po zadaniu obrażeń przeciwnikowi zostanie mu mniej niż 20 życia, zostaje zabity" }),
            ],
        ),
        weapon(
            "melee-miecz-dwureczny",
            "Miecz dwuręczny",
            Melee,
            ItemPrice::FixedSilver { silver: 60 },
            20.0,
            vec![
                act(ActionRow { card: 0, name: "Pchnięcie", cost: 2.0, range: "Mele", hit: "d20+dex", dmg: "2d6+(dex+str)", targets: "3 w rzędzie", turn: "Gracza", desc: "Potężny atak na wprost" }),
                act(ActionRow { card: 1, name: "Cięcie z zamachu", cost: 2.0, range: "Mele/5ft", hit: "d20+dex", dmg: "2d6+(dex+str)", targets: "3 w łuku", turn: "Gracza", desc: "Potężny atak w łuku" }),
                act(ActionRow { card: 2, name: "Bloki", cost: 1.0, range: "Mele/5ft", hit: "", dmg: "", targets: "3", turn: "Wroga", desc: "Zniwecz jedną akcję sąsiadującego przeciwnika (save: d20+2xdex>rzut na trafienie wroga) || Możliwe 3 użycia" }),
                act(ActionRow { card: 10, name: "Przygotowanie", cost: 1.0, range: "", hit: "", dmg: "", targets: "", turn: "Sojusznika/Wroga", desc: "Użyj dowolną kartę miecza dwuręcznego" }),
            ],
        ),
        weapon(
            "melee-mlot-dwureczny",
            "Młot dwuręczny",
            Melee,
            ItemPrice::FixedSilver { silver: 30 },
            20.0,
            vec![
                act(ActionRow { card: 0, name: "Uderzenie", cost: 2.0, range: "5ft", hit: "d20+1/2dex", dmg: "d12+2xstr", targets: "1", turn: "Gracza", desc: "Przeciwnik zostaje przesunięty na koniec turn ordera (save: d20+str>15+2xstr)" }),
                act(ActionRow { card: 6, name: "Trzęsienie ziemi", cost: 3.0, range: "5ft", hit: "d20", dmg: "d12+2xstr", targets: "1", turn: "Gracza", desc: "Zniwecz akcję istot sąsiadujących z polem ataku (save: d20+str>15+2xstr) || Istoty na sąsiadujących polach otrzymują d4+str dmg" }),
                act(ActionRow { card: 10, name: "Miażdżący cios", cost: 2.0, range: "Mele", hit: "d20", dmg: "2d12+4xstr", targets: "1", turn: "Gracza", desc: "Spraw, że sąsiedzi przeciwnika mogą go raz zaatakować za darmo (save: d20+str>15+2xstr)" }),
            ],
        ),
        weapon(
            "melee-wlocznia-dluga",
            "Włócznia długa",
            Melee,
            ItemPrice::FixedSilver { silver: 20 },
            20.0,
            vec![
                act(ActionRow { card: 0, name: "Pchnięcia", cost: 2.0, range: "10ft", hit: "d20+dex", dmg: "d8+2xstr", targets: "3", turn: "Gracza/Wroga", desc: "W trakcie swojej tury możesz wykonać tylko jeden atak || Możesz wykonać tylko jeden atak na przeciwnika pozostającego w twojej strefie kontroli || Odpychasz wroga o 5ft (d20+str>13+str)" }),
                act(ActionRow { card: 5, name: "Ściana włóczni", cost: 1.0, range: "10ft", hit: "d20+dex", dmg: "d8+2xstr", targets: "3", turn: "Sojusznika", desc: "Aktywuj \"Pchnięcia\" po tym jak twój sojusznik aktywuje \"Pchnięcia\"" }),
                act(ActionRow { card: 10, name: "Przygotowanie", cost: 0.0, range: "", hit: "", dmg: "", targets: "", turn: "Gracza", desc: "Wszystkie pchnięcia do końca następnej tury zadają d8+3xstr" }),
            ],
        ),
        weapon(
            "melee-morningstar",
            "Morning star dwuręczny",
            Melee,
            ItemPrice::FixedSilver { silver: 25 },
            20.0,
            vec![
                act(ActionRow { card: 0, name: "Zamachy", cost: 1.0, range: "5ft", hit: "d20+dex", dmg: "d8+1.5str", targets: "2", turn: "Gracza", desc: "Odpycha 5ft || Możesz przerzucić 2 kostki w trakcie używania tej karty" }),
                act(ActionRow { card: 3, name: "Złapanie", cost: 1.0, range: "10ft", hit: "d20+dex", dmg: "d6+str", targets: "1", turn: "Gracza", desc: "Przewracasz i przeciągasz istotę 10ft w wybranym kierunku nie oddalając jej od siebie (save: d20+str>16+2str)" }),
                act(ActionRow { card: 6, name: "Szybkie uderzenia", cost: 1.5, range: "5ft", hit: "d20+dex", dmg: "d8+1.5str", targets: "3", turn: "Gracza", desc: "Możesz przerzucić 6 kostek w trakcie używania tej karty" }),
                act(ActionRow { card: 10, name: "Wspólne złapanie", cost: 1.5, range: "5ft", hit: "d20+dex", dmg: "d8+1.5str", targets: "6", turn: "Sojusznika", desc: "Gdy sojusznik zaatakuje przeciwnika, możesz wykonać \"Zamachy\" || Sojusznik otrzymuje możliwość przerzucenia jednej ze swoich kostek w trakcie ataku" }),
            ],
        ),
        weapon(
            "melee-halabarda",
            "Halabarda",
            Melee,
            ItemPrice::FixedSilver { silver: 75 },
            20.0,
            vec![
                act(ActionRow { card: 0, name: "Pchnięcie", cost: 2.0, range: "5ft", hit: "d20+dex", dmg: "d4+2xstr", targets: "3", turn: "Gracza/Wroga", desc: "W trakcie swojej tury możesz wykonać tylko jeden atak || Możesz wykonać tylko jeden atak na przeciwnika pozostającego w twojej strefie kontroli || Odpychasz wroga o 5ft (d20+str>13+2xstr)" }),
                act(ActionRow { card: 1, name: "Wbicie szpikulca", cost: 2.0, range: "5ft", hit: "d20+1/2dex", dmg: "d10+2xstr", targets: "1", turn: "Gracza", desc: "Przeciwnik zostaje przesunięty na koniec turn ordera (save: d20+str>15+2xstr)" }),
                act(ActionRow { card: 2, name: "Przyciągnięcie", cost: 2.0, range: "10ft", hit: "d20+1/2dex", dmg: "d6+2xstr", targets: "1", turn: "Gracza", desc: "Przyciągasz istotę 10ft w wybranym kierunku (save: d20+str>16+2str)" }),
                act(ActionRow { card: 3, name: "Zamach toporem", cost: 2.0, range: "5ft", hit: "d20+1dex", dmg: "d8+2xstr", targets: "1", turn: "Gracza", desc: "Jeżeli po zadaniu obrażeń przeciwnikowi zostanie mu mniej niż 6 życia, zostaje zabity" }),
            ],
        ),
    ]
}

fn ranged_weapons() -> Vec<ItemTemplate> {
    use ItemCategory::Ranged;
    vec![
        weapon(
            "ranged-oszczep",
            "Oszczep",
            Ranged,
            ItemPrice::FixedSilver { silver: 5 },
            5.0,
            vec![
                act(ActionRow { card: 0, name: "Rzut/pchnięcie", cost: 1.0, range: "15/30/Mele", hit: "d20+dex", dmg: "d8+str", targets: "1", turn: "Gracza", desc: "Zmniejsza ruch wroga o 15ft, w następnej turze" }),
                act(ActionRow { card: 5, name: "Przebicie", cost: 1.0, range: "15/Mele", hit: "d20+dex", dmg: "d8+str", targets: "2 w rzędzie", turn: "Gracza", desc: "Potężne pchnięcie lub rzut z bliska w przeciwnika" }),
                act(ActionRow { card: 10, name: "Szybki rzut", cost: 0.0, range: "15/30", hit: "d20+dex", dmg: "d8+str", targets: "1", turn: "Wroga", desc: "Wykonaj atak gdy przeciwnik wejdzie w zasięg twojego rzutu || Zmniejsza ruch wroga o 15ft, w tej turze" }),
            ],
        ),
        weapon(
            "ranged-toporek",
            "Toporek do rzucania",
            Ranged,
            ItemPrice::FixedSilver { silver: 4 },
            3.3,
            vec![
                act(ActionRow { card: 0, name: "Rzut/zamach", cost: 0.75, range: "20/40/Mele", hit: "d20+dex", dmg: "d4+1/2str", targets: "1", turn: "Gracza", desc: "Zwykły atak toporkiem" }),
                act(ActionRow { card: 5, name: "Szybkie ataki", cost: 1.5, range: "20/40/Mele", hit: "d20+dex", dmg: "d4+1/2str", targets: "2", turn: "Gracza", desc: "Otrzymujesz dwie karty \"Rzutu/zamachu\"" }),
                act(ActionRow { card: 10, name: "Sieczka", cost: 1.5, range: "Mele", hit: "d20+2xdex", dmg: "d4+str", targets: "6", turn: "Gracza", desc: "Wykonujesz ataki w wroga, do momentu w którym któryś z nich nie trafi lub gdy wykonasz ich 6" }),
            ],
        ),
        weapon(
            "ranged-noze",
            "Noże do rzucania",
            Ranged,
            ItemPrice::FixedSilver { silver: 3 },
            2.5,
            vec![
                act(ActionRow { card: 0, name: "Rzut/Pchnięcie", cost: 0.0, range: "25/50/Mele", hit: "d20+dex", dmg: "d4+1/2dex", targets: "1", turn: "Gracza", desc: "Zwykły atak sztyletem" }),
                act(ActionRow { card: 5, name: "Szybkie ataki", cost: 1.0, range: "25/50/Mele", hit: "d20+dex", dmg: "d4+1/2dex", targets: "3", turn: "Gracza", desc: "Otrzymujesz 3 karty \"Rzutu/Pchnięcia\"" }),
                act(ActionRow { card: 10, name: "Nawałnica ostrzy", cost: 1.5, range: "25/50", hit: "d20+dex", dmg: "d4", targets: "X", turn: "Gracza", desc: "Możesz wykonać rzuty wszystkimi wyjętymi przez ciebie nożami" }),
            ],
        ),
        weapon(
            "ranged-kusza-reczna",
            "Kusza ręczna",
            Ranged,
            ItemPrice::FixedSilver { silver: 25 },
            7.5,
            vec![
                act(ActionRow { card: 0, name: "Strzał", cost: 2.0, range: "40/200", hit: "d20+dex", dmg: "d10+4", targets: "1", turn: "Gracza", desc: "Zwykły strzał (1 bełt)" }),
                act(ActionRow { card: 4, name: "Strzał w brzuch", cost: 2.0, range: "40/200", hit: "d20+2xdex", dmg: "d10+4", targets: "1", turn: "Gracza", desc: "Przebij mu żołądek (1 bełt)" }),
                act(ActionRow { card: 7, name: "Strzał w stópki", cost: 2.0, range: "40/200", hit: "d20+dex", dmg: "d8+2", targets: "1", turn: "Gracza", desc: "Przeciwnik nie może się ruszyć w tej turze (1 bełt)" }),
                act(ActionRow { card: 10, name: "Strzał w głowę", cost: 2.0, range: "40/200", hit: "d20+1/2xdex", dmg: "2d10+8", targets: "1", turn: "Gracza", desc: "Z tego się nie pozbiera (1 bełt)" }),
            ],
        ),
        weapon(
            "ranged-kusza-ciezka",
            "Kusza ciężka",
            Ranged,
            ItemPrice::FixedSilver { silver: 80 },
            20.0,
            vec![
                act(ActionRow { card: 0, name: "Strzał", cost: 3.0, range: "80/400", hit: "d20+dex", dmg: "2d10+8", targets: "1", turn: "Gracza", desc: "Zwykły strzał (1 bełt)" }),
                act(ActionRow { card: 4, name: "Przyczajenie", cost: 2.0, range: "80/400", hit: "d20+dex", dmg: "2d10+8", targets: "1", turn: "Wroga", desc: "Gdy wróg pojawi się w twoim polu widzenia możesz wykonać \"Strzał\" (1 bełt)" }),
                act(ActionRow { card: 8, name: "Strzał przebijający", cost: 3.0, range: "80/400", hit: "d20+1/2dex", dmg: "2d8+4", targets: "2 w rzędzie", turn: "Gracza", desc: "Strzał ale nie tylko cel dostanie (1 bełt)" }),
                act(ActionRow { card: 10, name: "Strzał w głowę", cost: 3.0, range: "80/400", hit: "d20+dex", dmg: "3d10+12", targets: "1", turn: "Gracza", desc: "Twój dex wlicza się do wyrzuconej kostki na trafienie (np. 17+3dex = kryt)" }),
            ],
        ),
        weapon(
            "ranged-luk-krotki",
            "Łuk krótki",
            Ranged,
            ItemPrice::FixedSilver { silver: 65 },
            7.5,
            vec![
                act(ActionRow { card: 0, name: "Strzał", cost: 1.0, range: "40/200", hit: "d20+dex", dmg: "d8+1/2str", targets: "1", turn: "Gracza", desc: "Po udanym trafieniu możesz otrzymać adv na kolejne trafienia lub dmg na tego przeciwnika w tej turze (1 strzała)" }),
                act(ActionRow { card: 7, name: "Szybkie strzały", cost: 1.5, range: "30/200", hit: "d20+1/2dex", dmg: "d6+1/2str", targets: "3", turn: "Gracza", desc: "Po udanym trafieniu możesz otrzymać adv na kolejne trafienia lub dmg na tego przeciwnika w tej turze (3 strzały)" }),
                act(ActionRow { card: 10, name: "Deszcz strzał", cost: 2.0, range: "120", hit: "", dmg: "d4+1/2str", targets: "5 pól", turn: "Gracza", desc: "Istoty na 5 sąsiadujących polach otrzymują obrażenia krytyczne przy nieudanym rzucie obronnym (save: d20+dex>14+dex) (8 strzał)" }),
            ],
        ),
        weapon(
            "ranged-luk-dlugi",
            "Łuk długi",
            Ranged,
            ItemPrice::FixedSilver { silver: 100 },
            20.0,
            vec![
                act(ActionRow { card: 0, name: "Strzał", cost: 2.0, range: "60/400", hit: "d20+dex", dmg: "d8+str", targets: "1", turn: "Gracza", desc: "Twój dex wlicza się do wyrzuconej kostki na trafienie (np. 17+3dex = kryt) (1 strzała)" }),
                act(ActionRow { card: 5, name: "Celny strzał", cost: 2.0, range: "80/400", hit: "d20+d4+2dex", dmg: "d8+1.5str", targets: "1", turn: "Gracza", desc: "Twój dex wlicza się do wyrzuconej kostki na trafienie (np. 17+3dex = kryt) (1 strzała)" }),
                act(ActionRow { card: 10, name: "Strzał w oko", cost: 2.0, range: "120/400", hit: "2d20+2d8+2dex", dmg: "d8+2str", targets: "1", turn: "Gracza", desc: "Twój dex wlicza się do wyrzuconej kostki na trafienie || Jeżeli wynik na trafienie > 40, zadaj 4x obrażenia (1 strzała)" }),
            ],
        ),
        weapon(
            "ranged-samopal",
            "Samopał",
            Ranged,
            ItemPrice::FixedSilver { silver: 150 },
            10.0,
            vec![
                act(ActionRow { card: 0, name: "Strzał", cost: 1.0, range: "30/50", hit: "d12+d4+dex", dmg: "3d6+6", targets: "1", turn: "Gracza", desc: "Zwykły strzał (1 kula)" }),
                act(ActionRow { card: 5, name: "Kartacz", cost: 1.0, range: "15", hit: "", dmg: "2d6+3", targets: "3 w łuku", turn: "Gracza", desc: "Istoty otrzymują obrażenia przy nieudanym rzucie obronnym (save: d20+str>16) (1 kula)" }),
                act(ActionRow { card: 10, name: "Strzał w łeb", cost: 1.0, range: "Mele", hit: "d20+4dex", dmg: "3d6+6", targets: "1", turn: "Gracza", desc: "Jeżeli trafisz, obrażenia są podwajane (1 kula)" }),
            ],
        ),
        weapon(
            "ranged-muszkiet",
            "Muszkiet",
            Ranged,
            ItemPrice::FixedSilver { silver: 300 },
            20.0,
            vec![
                act(ActionRow { card: 0, name: "Strzał", cost: 2.0, range: "30/120", hit: "d12+d4+dex", dmg: "8d6+12", targets: "1", turn: "Gracza", desc: "Zwykły strzał (1 kula)" }),
                act(ActionRow { card: 10, name: "Kulka w łeb", cost: 2.0, range: "60/120", hit: "2d12+2xdex", dmg: "10d6+12", targets: "1", turn: "Gracza", desc: "Zwykły strzał, ale celniejszy (1 kula)" }),
            ],
        ),
    ]
}

fn ammunition() -> Vec<ItemTemplate> {
    vec![
        ammo("ammo-belt", "Bełt", 1, 0.5, "Standardowy bełt do kuszy.", "", ""),
        ammo("ammo-belt-ciezki", "Bełt ciężki", 6, 0.5, "Ciężki bełt przebijający.", "-2", "d4/d4+4"),
        ammo("ammo-belt-plonacy", "Płonący bełt", 4, 0.5, "Adv na ataki w płonącego przeciwnika (save: d20+str<13)", "-2", "d4/2xd4"),
        ammo("ammo-strzala", "Strzała", 1, 0.5, "Standardowa strzała do łuku.", "", ""),
        ammo("ammo-strzala-gietka", "Strzała giętka", 3, 0.5, "Ruch wroga zmniejszony zostaje o 10ft", "-1", "d4/d4 + str"),
        ammo("ammo-strzala-plonaca", "Płonąca strzała", 4, 0.5, "Adv na ataki w płonącego przeciwnika (save: d20+str<13)", "-1", "d4/2xd4"),
        ammo("ammo-kula", "Kula", 5, 1.0, "Standardowa kula do broni palnej.", "", ""),
        ammo("ammo-rozbijajaca", "Amunicja rozbijająca", 10, 1.0, "Kula rozbijająca.", "-2", "d6+stała --> 2d4 + 0.5 stała"),
        ammo("ammo-przeciwpancerna", "Amunicja przeciwpancerna", 20, 1.0, "Kula przeciwpancerna.", "+1", "d6+stała --> d8 + 1.5 stała"),
    ]
}

fn shields() -> Vec<ItemTemplate> {
    use ItemCategory::Shield;
    let round_actions = |break_bonus: &str| {
        vec![
            act(ActionRow { card: 0, name: "Blok/Pchnięcie", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d6+str", targets: "1", turn: "Gracza/Wroga", desc: &format!("Możesz dokonać ataku lub zablokować jeden atak wroga (d20+{break_bonus}<dmg wroga --> tarcza zostaje zniszczona)") }),
            act(ActionRow { card: 5, name: "Pozycja obronna", cost: 1.0, range: "", hit: "", dmg: "", targets: "", turn: "Gracza/Sojusznika", desc: &format!("Możesz zablokować 2 ataki wroga (d20+{break_bonus}<dmg wroga --> tarcza zostaje zniszczona)") }),
            act(ActionRow { card: 10, name: "Szarża", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d6+2xstr", targets: "1", turn: "Gracza", desc: "Otrzymujesz 15ft ruchu (raz na turę) || Przeciwnik w którego uderzysz zostaje wyrzucony na koniec turn ordera" }),
        ]
    };
    let kite_actions = |break_bonus: &str| {
        vec![
            act(ActionRow { card: 0, name: "Blok/Pchnięcie", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d4+str", targets: "1", turn: "Gracza/Wroga", desc: &format!("Możesz dokonać ataku lub zablokować jeden atak wroga (d20+{break_bonus}<dmg wroga --> tarcza zostaje zniszczona)") }),
            act(ActionRow { card: 5, name: "Pozycja obronna", cost: 1.0, range: "", hit: "", dmg: "", targets: "", turn: "Gracza/Sojusznika", desc: &format!("Możesz zablokować 2 ataki wroga wymierzone w ciebie lub sojusznika (d20+{break_bonus}<dmg wroga --> tarcza zostaje zniszczona)") }),
            act(ActionRow { card: 10, name: "Szarża", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d4+2xstr", targets: "1", turn: "Gracza", desc: "Otrzymujesz 15ft ruchu (raz na turę) || Przeciwnik w którego uderzysz zostaje wyrzucony na koniec turn ordera" }),
        ]
    };
    let buckler_actions = |break_bonus: &str| {
        vec![
            act(ActionRow { card: 0, name: "Blok/Cios", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d4+2xstr", targets: "1", turn: "Gracza/Wroga", desc: &format!("Możesz dokonać ataku lub zablokować jeden atak wroga (d20+{break_bonus}<dmg wroga --> tarcza zostaje zniszczona)") }),
            act(ActionRow { card: 10, name: "Mistrz uników", cost: 1.0, range: "", hit: "", dmg: "", targets: "", turn: "Gracza", desc: "Do końca walki otrzymujesz +2ac" }),
        ]
    };
    let roman_actions = |break_bonus: &str, wall_card: i32| {
        vec![
            act(ActionRow { card: 0, name: "Blok/Cios", cost: 1.0, range: "Mele", hit: "d20+dex", dmg: "d4+1/2str", targets: "1", turn: "Gracza/Wroga", desc: &format!("Możesz dokonać ataku lub zablokować jeden atak wroga (d20+{break_bonus}<dmg wroga --> tarcza zostaje zniszczona)") }),
            act(ActionRow { card: wall_card, name: "Ściana tarcz", cost: 1.0, range: "", hit: "", dmg: "", targets: "", turn: "Gracza/Sojusznika", desc: &format!("Możesz zablokować 3 ataki wroga wymierzone w ciebie lub sojusznika (d20+{break_bonus}<dmg wroga --> tarcza zostaje zniszczona)") }),
            act(ActionRow { card: 10, name: "Nieporuszalny obiekt", cost: 1.0, range: "", hit: "", dmg: "", targets: "", turn: "Gracza", desc: &format!("Możesz zablokować wszystkie ataki wroga wymierzone w ciebie (d20+{break_bonus}<dmg wroga --> tarcza zostaje zniszczona) || Wróg nie może wyjść z twojej strefy kontroli") }),
        ]
    };

    vec![
        weapon("shield-okragla-drewno", "Tarcza okrągła (drewniana)", Shield, ItemPrice::FixedSilver { silver: 5 }, 7.5, round_actions("4")),
        weapon("shield-migdalowata-drewno", "Tarcza migdałowata (drewniana)", Shield, ItemPrice::FixedSilver { silver: 5 }, 10.0, kite_actions("6")),
        weapon("shield-puklerz-drewno", "Puklerz (drewniany)", Shield, ItemPrice::FixedSilver { silver: 3 }, 5.0, buckler_actions("12")),
        weapon("shield-rzymska-drewno", "Tarcza rzymska (drewniana)", Shield, ItemPrice::FixedSilver { silver: 10 }, 10.0, roman_actions("8", 6)),
        weapon("shield-okragla-zelazo", "Tarcza okrągła (żelazna)", Shield, ItemPrice::FixedSilver { silver: 50 }, 7.5, round_actions("8")),
        weapon("shield-migdalowata-zelazo", "Tarcza migdałowata (żelazna)", Shield, ItemPrice::FixedSilver { silver: 50 }, 10.0, kite_actions("12")),
        weapon("shield-puklerz-zelazo", "Puklerz (żelazny)", Shield, ItemPrice::FixedSilver { silver: 30 }, 5.0, buckler_actions("16")),
        weapon("shield-rzymska-zelazo", "Tarcza rzymska (żelazna)", Shield, ItemPrice::FixedSilver { silver: 100 }, 10.0, roman_actions("12", 5)),
    ]
}

fn armors() -> Vec<ItemTemplate> {
    vec![
        armor_item(
            "armor-skorzana",
            "Zbroja skórzana",
            ArmorTier::Leather,
            ItemPrice::FixedSilver { silver: 15 },
            "1 slot zbroi · +5 HP · 0 redukcji · brak kar do statystyk.",
        ),
        armor_item(
            "armor-polplytowa",
            "Zbroja półpłytowa",
            ArmorTier::HalfPlate,
            ItemPrice::FixedSilver { silver: 30 },
            "1 slot zbroi · +5 HP · 1 redukcji · kary: Obr -0.5, PA -0.25, Wytrw -0.125, Ruch -1.",
        ),
        armor_item(
            "armor-plytowa",
            "Zbroja płytowa",
            ArmorTier::Plate,
            ItemPrice::FixedSilver { silver: 50 },
            "1 slot zbroi · +5 HP · 3 redukcji · kary: Obr -1, PA -0.5, Wytrw -0.25, Ruch -1.5.",
        ),
        armor_item(
            "armor-stalowa",
            "Zbroja stalowa",
            ArmorTier::Steel,
            ItemPrice::Formula {
                label: "Cena MG".to_string(),
            },
            "1 slot zbroi · +5 HP · 5 redukcji · kary: Obr -2, PA -1, Wytrw -0.5, Ruch -2.",
        ),
    ]
}

fn gear_and_consumables() -> Vec<ItemTemplate> {
    vec![
        // Clothing (supports pockets toggle: +20% price, +5 quick space or +5 backpack when armored)
        clothing(
            "cloth-chlopskie",
            "Ubrania chłopskie",
            5,
            "Wyglądasz jak chłop || Możesz nosić jeden zestaw bez kary do miejsca w eq || Opcja kieszeni (+20%): +5 Podręczne (lub +5 Plecak w zbroi).",
        ),
        clothing(
            "cloth-mieszczanskie",
            "Ubrania mieszczańskie",
            50,
            "Wyglądasz jak mieszczanin || Możesz nosić jeden zestaw bez kary do miejsca w eq || Opcja kieszeni (+20%): +5 Podręczne (lub +5 Plecak w zbroi).",
        ),
        clothing(
            "cloth-szlacheckie",
            "Ubrania szlacheckie",
            500,
            "Wyglądasz jak szlachcic || Możesz nosić jeden zestaw bez kary do miejsca w eq || Opcja kieszeni (+20%): +5 Podręczne (lub +5 Plecak w zbroi).",
        ),
        // Containers & Belts
        container_item(
            "gear-plecak",
            "Plecak",
            ItemPrice::FixedSilver { silver: 10 },
            5.0,
            ContainerKind::Backpack,
            10.0,
            "Dodaje +10 miejsca w Plecaku || Aktywny maksymalnie jeden plecak (bez kary do wagi).",
        ),
        container_item(
            "gear-plecak-podroznika",
            "Plecak podróżnika",
            ItemPrice::FixedSilver { silver: 40 },
            7.5,
            ContainerKind::Backpack,
            20.0,
            "Dodaje +20 miejsca w Plecaku || Aktywny maksymalnie jeden plecak (bez kary do wagi).",
        ),
        container_item(
            "gear-kolczan",
            "Kołczan",
            ItemPrice::FixedSilver { silver: 4 },
            1.0,
            ContainerKind::Quiver,
            10.0,
            "Dodaje +10 miejsca w Kołczanie (do 20 strzał/bełtów) || Aktywny maksymalnie jeden kołczan.",
        ),
        container_item(
            "gear-pasek",
            "Pasek z mocowaniem",
            ItemPrice::Formula {
                label: "4/20/100 Ag".to_string(),
            },
            0.2,
            ContainerKind::Belt,
            5.0,
            "Dodaje +5 Miejsca Podręcznego || Aktywny maksymalnie jeden pasek (bez kary do wagi).",
        ),
        // Unified Repair Kit (ADR-007)
        ItemTemplate {
            id: "repair-kit".to_string(),
            name: "Zestaw naprawczy".to_string(),
            category: ItemCategory::RepairKit,
            description: "Jednolity zestaw naprawczy pancerza || Wybierz budżet napraw X (srebra): koszt 1.5·X Ag, zajmowane miejsce 0.05·X (maleje przy użyciu) || Możesz dzielić i łączyć zestawy według srebra.".to_string(),
            space_taken: 0.0,
            price: ItemPrice::Formula {
                label: "1.5×X Ag".to_string(),
            },
            action_cost_note: "1h (poza walką)".to_string(),
            modifiers: Vec::new(),
            actions: Vec::new(),
            armor_tier: None,
            container: None,
            consumable: None,
            magic_capacity: None,
            supports_pockets: false,
            is_repair_kit: true,
        },
        // Consumables & Supplies
        consumable_item(ConsumableRow {
            id: "cons-opatrunek",
            name: "Opatrunek",
            category: ItemCategory::Consumable,
            price: ItemPrice::FixedSilver { silver: 4 },
            space_taken: 0.2,
            action_cost_note: "Raz po walce",
            description: "Można go użyć raz po każdej walce, leczy d4 za każde 10 życia postaci + wis (obrażenia z ostatniej walki).",
            effect: ConsumableEffect::DynamicHeal,
        }),
        consumable_item(ConsumableRow {
            id: "cons-leki",
            name: "Leki",
            category: ItemCategory::Consumable,
            price: ItemPrice::FixedSilver { silver: 20 },
            space_taken: 0.1,
            action_cost_note: "10 min",
            description: "Leczy połowę max HP po krótkim odpoczynku.",
            effect: ConsumableEffect::DynamicHeal,
        }),
        consumable_item(ConsumableRow {
            id: "cons-mikstura-mala",
            name: "Mała mikstura",
            category: ItemCategory::Consumable,
            price: ItemPrice::ApproxSilver { silver: 30 },
            space_taken: 0.2,
            action_cost_note: "5 akcji",
            description: "Efekt zależy od rodzaju mikstury.",
            effect: ConsumableEffect::GenericUse,
        }),
        consumable_item(ConsumableRow {
            id: "cons-mikstura-srednia",
            name: "Średnia mikstura",
            category: ItemCategory::Consumable,
            price: ItemPrice::ApproxSilver { silver: 100 },
            space_taken: 0.25,
            action_cost_note: "5 akcji",
            description: "Efekt zależy od rodzaju mikstury.",
            effect: ConsumableEffect::GenericUse,
        }),
        consumable_item(ConsumableRow {
            id: "cons-mikstura-duza",
            name: "Duża mikstura",
            category: ItemCategory::Consumable,
            price: ItemPrice::ApproxSilver { silver: 400 },
            space_taken: 0.3,
            action_cost_note: "5 akcji",
            description: "Efekt zależy od rodzaju mikstury.",
            effect: ConsumableEffect::GenericUse,
        }),
        consumable_item(ConsumableRow {
            id: "supply-zaopatrzenie",
            name: "Zaopatrzenie",
            category: ItemCategory::Supply,
            price: ItemPrice::FixedSilver { silver: 1 },
            space_taken: 0.1,
            action_cost_note: "1 dziennie",
            description: "Woda, jedzenie, liny, pochodnie (zużywasz 1 dziennie + na różne akcje).",
            effect: ConsumableEffect::GenericUse,
        }),
        // Magic Stones
        magic_stone("magic-kamien-maly", "Mały kamień magiczny", 10, 0.1, 8),
        magic_stone("magic-kamien-sredni", "Średni kamień magiczny", 100, 0.2, 32),
        magic_stone("magic-kamien-duzy", "Duży kamień magiczny", 1000, 0.3, 128),
    ]
}
