use astralia_world::settings::current as runtime_rules;

use astralia_core::domain::map_pins::{self, MapPin, PinEdit};
use astralia_protocol::canonical::{self as cn, basic_features as bf, extended_features as ef};
use bytes::Bytes;
use prost::Message;
use rand::{
    Rng, SeedableRng,
    rngs::StdRng,
    seq::{IndexedRandom, SliceRandom},
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

mod shops {
    use super::{BasicFeatureContext, BasicFeatureState, OutboundPacket, bf, cn, ef};
    use cn::profile_resources::{ShopEntry, ShopGoodsEntry, ShopRefresh, ShopRefreshKind, ShopsResources};
    use prost::Message;
    use std::collections::{BTreeMap, BTreeSet, HashMap};
    use time::{Date, Duration, OffsetDateTime, Time, UtcOffset};

    const LOCAL_SHOP_PRICE_MORA: u32 = 1;

    pub(crate) fn shop_sdk_routes() -> axum::Router {
        use axum::routing::get;
        let mut routes = axum::Router::new().route("/local-shop/sdk-products", get(shop_sdk_products));
        for business in ["hk4e_global", "hk4e_cn"] {
            for operation in ["listPriceTier", "listPriceTierV2"] {
                routes = routes.route(
                    &format!("/{business}/mdk/shopwindow/shopwindow/{operation}"),
                    get(shop_sdk_prices).post(shop_sdk_prices),
                );
            }
        }
        routes
    }

    async fn shop_sdk_products() -> axum::Json<serde_json::Value> {
        let resources = cn::profile_resources::loaded();
        let products: BTreeMap<_, _> = resources
            .as_ref()
            .and_then(|r| r.shops.as_ref())
            .into_iter()
            .flat_map(|catalog| &catalog.shops)
            .flat_map(|shop| {
                shop.mcoin_products
                    .iter()
                    .map(|row| (&row.product_id, &row.price_tier))
                    .chain(shop.card_products.iter().map(|row| (&row.product_id, &row.price_tier)))
            })
            .filter(|(id, tier)| !id.is_empty() && !tier.is_empty())
            .collect();
        let data: Vec<_> = products.into_iter().map(|(id, tier)| serde_json::json!({
        "productIdentifier": id, "priceTier": tier, "price": LOCAL_SHOP_PRICE_MORA,
        "currencyCode": "MORA", "currencySymbol": "モラ", "showPrice": format!("{LOCAL_SHOP_PRICE_MORA}モラ"),
        "localizedTitle": "", "localizedDescription": ""
    })).collect();
        if data.is_empty() {
            return axum::Json(serde_json::json!({"ret": -1, "msg": "", "data": []}));
        }
        axum::Json(serde_json::json!({"ret": 0, "msg": "", "data": data}))
    }

    fn shop_sdk_price_data(catalog: &ShopsResources) -> Option<serde_json::Value> {
        let tiers: BTreeSet<_> = catalog
            .shops
            .iter()
            .flat_map(|shop| {
                shop.mcoin_products
                    .iter()
                    .map(|row| row.price_tier.as_str())
                    .chain(shop.card_products.iter().map(|row| row.price_tier.as_str()))
            })
            .filter(|tier| !tier.is_empty())
            .collect();
        if tiers.is_empty() {
            return None;
        }
        let tiers: Vec<_> = tiers
            .into_iter()
            .map(|tier| {
                serde_json::json!({
                    "tier_id": tier,
                    "t_price": [{
                        "currency": "MORA", "symbol": "モラ ",
                        "price": LOCAL_SHOP_PRICE_MORA, "amount_display": LOCAL_SHOP_PRICE_MORA.to_string()
                    }]
                })
            })
            .collect();
        Some(serde_json::json!({"suggest_currency": "MORA", "currency": "MORA", "tiers": tiers}))
    }

    async fn shop_sdk_prices() -> axum::Json<serde_json::Value> {
        let data = cn::profile_resources::loaded()
            .as_ref()
            .and_then(|resources| resources.shops.as_ref())
            .and_then(shop_sdk_price_data);
        if let Some(data) = data {
            axum::Json(serde_json::json!({"retcode": 0, "message": "OK", "data": data}))
        } else {
            axum::Json(serde_json::json!({"retcode": -1, "message": ""}))
        }
    }

    #[derive(Clone, PartialEq, Message)]
    pub(super) struct Stock {
        #[prost(uint32, tag = "1")]
        pub shop_type: u32,
        #[prost(uint32, tag = "2")]
        pub goods_id: u32,
        #[prost(uint32, tag = "3")]
        refresh_time: u32,
        #[prost(uint32, tag = "4")]
        count: u32,
    }

    #[derive(Clone, PartialEq, Message)]
    pub(super) struct RechargeProductState {
        #[prost(uint32, tag = "1")]
        purchases: u32,
        #[prost(int64, tag = "2")]
        expiry_day: i64,
        #[prost(int64, optional, tag = "3")]
        last_reward_day: Option<i64>,
    }

    pub(super) fn recharge_day(catalog: &ShopsResources, now: u32) -> i64 {
        let reset_offset = i64::from(catalog.utc_offset_hours) - i64::from(catalog.reset_hour);
        (i64::from(now) + reset_offset * 3_600).div_euclid(86_400)
    }

    fn window_is_open(now: u32, begin: u32, end: u32) -> bool {
        now >= begin && (end == 0 || now <= end)
    }

    fn next_refresh(catalog: &ShopsResources, rule: Option<ShopRefresh>, begin: u32, now: u32) -> u32 {
        fn calculate(catalog: &ShopsResources, rule: ShopRefresh, begin: u32, now: u32) -> Option<u32> {
            let offset = UtcOffset::from_hms(catalog.utc_offset_hours, 0, 0).ok()?;
            let hour = Time::from_hms(catalog.reset_hour, 0, 0).ok()?;
            let now = OffsetDateTime::from_unix_timestamp(now.into()).ok()?.to_offset(offset);
            let date = (now - Duration::hours(catalog.reset_hour.into())).date();
            let next = match rule.kind {
                ShopRefreshKind::Daily => {
                    let anchor = OffsetDateTime::from_unix_timestamp(begin.into())
                        .ok()?
                        .to_offset(offset);
                    let anchor = anchor.date();
                    let period = i64::from(rule.param);
                    let remaining =
                        period.checked_sub((date - anchor).whole_days().checked_rem_euclid(period)?)?;
                    date.checked_add(Duration::days(remaining))?
                }
                ShopRefreshKind::Weekly => {
                    let day = i64::from(date.weekday().number_from_monday());
                    let remaining = (i64::from(rule.param) - day - 1).rem_euclid(7) + 1;
                    date.checked_add(Duration::days(remaining))?
                }
                ShopRefreshKind::Monthly => {
                    let in_month = |month: Date| {
                        (1..=u8::try_from(rule.param).ok()?)
                            .rev()
                            .find_map(|day| month.replace_day(day).ok())
                    };
                    let candidate = in_month(date)?;
                    if candidate > date {
                        candidate
                    } else {
                        in_month(
                            date.replace_day(1)
                                .ok()?
                                .replace_month(date.month().next())
                                .ok()
                                .and_then(|next| {
                                    if next.month() < date.month() {
                                        next.replace_year(date.year() + 1).ok()
                                    } else {
                                        Some(next)
                                    }
                                })?,
                        )?
                    }
                }
            };
            next.with_time(hour)
                .assume_offset(offset)
                .unix_timestamp()
                .try_into()
                .ok()
        }
        rule.and_then(|rule| calculate(catalog, rule, begin, now))
            .unwrap_or_default()
    }

    fn shop_entry(catalog: &ShopsResources, shop_type: u32, now: u32) -> Option<&ShopEntry> {
        catalog.shops.iter().find(|shop| {
            shop.shop_type == shop_type
                && (shop.local_mora_goods || window_is_open(now, shop.begin_time, shop.end_time))
        })
    }

    fn activity_sheets(
        catalog: &ShopsResources,
        shop_type: u32,
        activity_window: Option<(u32, u32)>,
        now: u32,
    ) -> Option<Vec<bf::ActivityShopSheetInfo>> {
        let shop_rows = catalog.activity_shops.iter().filter(|shop| shop.shop_type == shop_type);
        if shop_rows.clone().next().is_none() {
            return None;
        }
        let Some((begin, end)) = activity_window else {
            return Some(Vec::new());
        };
        let schedules = cn::availability::events(begin, end).0;
        let mut sheets = BTreeMap::new();
        for shop in shop_rows {
            let Some((begin_time, end_time)) = schedules.open_window(shop.schedule_id, now) else {
                continue;
            };
            for sheet in shop.sheets.iter().filter(|sheet| sheet.unconditional) {
                sheets.insert(
                    sheet.id,
                    bf::ActivityShopSheetInfo {
                        sheet_id: sheet.id,
                        begin_time,
                        end_time,
                    },
                );
            }
        }
        Some(sheets.into_values().collect())
    }

    fn bought(state: &BasicFeatureState, shop_type: u32, goods_id: u32, refresh_time: u32) -> u32 {
        state
            .shop_bought
            .get(&(shop_type, goods_id))
            .filter(|entry| entry.refresh_time == refresh_time)
            .map_or(0, |entry| entry.count)
    }

    fn bag_entry(inventory: &BTreeMap<u64, cn::StoreItem>, id: u32) -> Option<&cn::StoreItem> {
        inventory
            .values()
            .find(|entry| entry.item_id == id && entry.material.is_some())
    }

    pub(super) fn bag_count(state: &BasicFeatureState, inventory: &BTreeMap<u64, cn::StoreItem>, id: u32) -> u32 {
        state
            .item_count_overrides
            .get(&id)
            .copied()
            .or_else(|| {
                bag_entry(inventory, id)
                    .and_then(|entry| entry.material.as_ref())
                    .map(|material| material.count)
            })
            .unwrap_or_default()
    }

    fn meets_condition(
        state: &BasicFeatureState,
        catalog: &ShopsResources,
        shop: &ShopEntry,
        row: &ShopGoodsEntry,
        now: u32,
        quests: &[u32],
    ) -> bool {
        match row.precondition.as_str() {
            "" | "SHOP_PRECONDITION_NONE" => true,
            "SHOP_PRECONDITION_SPECIFY" => {
                row.precondition_param != 0
                    && state
                        .shop_bought
                        .get(&(shop.shop_type, row.precondition_param))
                        .is_some_and(|entry| entry.count != 0)
            }
            "SHOP_PRECONDITION_HOME_LEVEL" => cn::profile_resources::loaded()
                .and_then(|profile| profile.world_map.as_ref().map(|world| world.home_level))
                .is_some_and(|level| row.precondition_param > 0 && level >= row.precondition_param),
            "SHOP_PRECONDITION_GCG_LEVEL" => {
                let required = row
                    .precondition_params
                    .first()
                    .and_then(|value| value.parse::<u32>().ok());
                required.is_some_and(|required| {
                    cn::profile_resources::loaded()
                        .and_then(|profile| profile.gcg_decks.as_ref()?.growth_levels.last().copied())
                        .is_some_and(|level| level >= required)
                })
            }
            "SHOP_PRECONDITION_QUEST_FINISH" | "SHOP_PRECONDITION_QUEST_FINISH_ANY" => {
                let mut ids = row
                    .precondition_params
                    .iter()
                    .flat_map(|param| param.split(','))
                    .filter_map(|id| id.parse::<u32>().ok())
                    .peekable();
                if ids.peek().is_none() {
                    row.precondition_param != 0 && quests.contains(&row.precondition_param)
                } else if row.precondition == "SHOP_PRECONDITION_QUEST_FINISH_ANY" {
                    ids.any(|id| quests.contains(&id))
                } else {
                    ids.all(|id| quests.contains(&id))
                }
            }
            "SHOP_PRECONDITION_REST" => {
                let mut limited = shop
                    .goods
                    .iter()
                    .filter(|entry| {
                        entry.buy_limit > 0
                            && matches!(entry.precondition.as_str(), "" | "SHOP_PRECONDITION_NONE")
                            && window_is_open(now, entry.begin_time, entry.end_time)
                    })
                    .peekable();
                limited.peek().is_some()
                    && limited.all(|entry| {
                        let reset = next_refresh(catalog, entry.refresh, entry.begin_time, now);
                        bought(state, shop.shop_type, entry.goods_id, reset) >= entry.buy_limit
                    })
            }
            _ => false,
        }
    }

    fn goods_packet(
        state: &BasicFeatureState,
        catalog: &ShopsResources,
        shop: &ShopEntry,
        row: &ShopGoodsEntry,
        now: u32,
        quests: &[u32],
    ) -> Option<bf::ShopGoods> {
        if !shop.local_mora_goods
            && (row.price_unresolved
                || !window_is_open(now, row.begin_time, row.end_time)
                || (row.precondition_hidden && !meets_condition(state, catalog, shop, row, now, quests)))
        {
            return None;
        }
        let item_id = if row.rotate_id == 0 {
            row.item_id
        } else {
            let offset = UtcOffset::from_hms(catalog.utc_offset_hours, 0, 0).ok()?;
            let month = |ts: u32| {
                let date = OffsetDateTime::from_unix_timestamp(ts.into()).ok()?.to_offset(offset)
                    - Duration::hours(catalog.reset_hour.into());
                Some(date.year() * 12 + i32::from(u8::from(date.month())))
            };
            let months = usize::try_from(month(now)? - month(row.begin_time)?).unwrap_or_default();
            *row.rotation_items.get(months.checked_rem(row.rotation_items.len())?)?
        };
        let refresh_time = next_refresh(catalog, row.refresh, row.begin_time, now);
        let sale = row
            .sales
            .iter()
            .find(|sale| window_is_open(now, sale.begin_time, sale.end_time));
        let has_city_discount = row.scoin > 0
            && shop.city_discount_level > 0
            && (1..100).contains(&shop.scoin_discount_rate)
            && super::profile_reputation_city(shop.city_id)
                .is_some_and(|city| city.max_level >= shop.city_discount_level);
        let scoin = if has_city_discount {
            (u64::from(row.scoin) * u64::from(shop.scoin_discount_rate)).div_ceil(100) as u32
        } else {
            row.scoin
        };
        let mut packet = bf::ShopGoods {
            goods_id: row.goods_id,
            goods_item: Some(bf::ItemParam {
                item_id,
                count: row.item_count,
            }),
            cost_item_list: row
                .cost_items
                .iter()
                .map(|&(item_id, count)| bf::ItemParam { item_id, count })
                .collect(),
            buy_limit: row.buy_limit,
            bought_num: bought(state, shop.shop_type, row.goods_id, refresh_time),
            scoin,
            hcoin: row.hcoin,
            mcoin: sale.map_or(row.mcoin, |sale| sale.mcoin),
            beyond_mcoin: row.beyond_mcoin,
            min_level: row.min_level,
            max_level: row.max_level,
            begin_time: row.begin_time,
            end_time: row.end_time,
            next_refresh_time: refresh_time,
            discount_id: sale.map_or(0, |sale| sale.id),
            discount_end_time: sale.map_or(0, |sale| sale.end_time),
            ..Default::default()
        };
        if shop.local_mora_goods {
            packet.scoin = LOCAL_SHOP_PRICE_MORA;
            packet.hcoin = 0;
            packet.mcoin = 0;
            packet.beyond_mcoin = 0;
            packet.cost_item_list.clear();
            packet.buy_limit = 0;
            packet.min_level = 0;
            packet.max_level = 0;
            packet.begin_time = 0;
            packet.end_time = 0;
            packet.discount_id = 0;
            packet.discount_end_time = 0;
        }
        Some(packet)
    }

    fn browse(
        state: &BasicFeatureState,
        catalog: &ShopsResources,
        shop_type: u32,
        now: u32,
        activity_window: Option<(u32, u32)>,
        quests: &[u32],
    ) -> Option<bf::Shop> {
        let shop = shop_entry(catalog, shop_type, now)?;
        let sheets = activity_sheets(catalog, shop_type, activity_window, now);
        if !shop.local_mora_goods && sheets.as_ref().is_some_and(Vec::is_empty) {
            return None;
        }
        let recommended_cards = shop.recommended_card_sources.iter().filter_map(|(id, &source)| {
            let product = catalog
                .shops
                .iter()
                .find(|entry| entry.shop_type == source)
                .and_then(|entry| entry.card_products.iter().find(|row| &row.product_id == id));

            shop_entry(catalog, source, now)?;
            product
        });
        let response = bf::Shop {
            shop_type,
            city_id: shop.city_id,
            shop_config_id: shop.shop_id,
            shop_entry_id: catalog
                .entrances
                .iter()
                .find(|entry| entry.shop_type == shop_type)
                .map_or(0, |entry| entry.id),
            mcoin_product_list: shop
                .mcoin_products
                .iter()
                .cloned()
                .map(|mut row| {
                    if let Some(saved) = state.recharge_products.get(&row.product_id) {
                        row.bought_num = saved.purchases;
                    }
                    row
                })
                .collect(),
            card_product_list: shop
                .card_products
                .iter()
                .chain(recommended_cards)
                .cloned()
                .map(|mut row| {
                    if let Some(saved) = state.recharge_products.get(&row.product_id) {
                        row.remain_reward_days =
                            u32::try_from((saved.expiry_day - recharge_day(catalog, now)).max(0))
                                .unwrap_or(u32::MAX);
                    }
                    row
                })
                .collect(),
            next_refresh_time: next_refresh(catalog, shop.refresh, shop.begin_time, now),
            goods_list: shop
                .goods
                .iter()
                .filter(|row| {
                    shop.local_mora_goods
                        || row.secondary_sheet_id == 0
                        || sheets.as_ref().is_none_or(|sheets| {
                            sheets.iter().any(|sheet| sheet.sheet_id == row.secondary_sheet_id)
                        })
                })
                .filter_map(|row| goods_packet(state, catalog, shop, row, now, quests))
                .collect(),
            ..Default::default()
        };

        Some(response)
    }

    fn add_total(map: &mut BTreeMap<u32, u32>, id: u32, units: u32, quantity: u32) -> Option<()> {
        let total = map.entry(id).or_default();
        *total = total.checked_add(units.checked_mul(quantity)?)?;
        Some(())
    }

    fn store_notifications(
        catalog: &ShopsResources,
        changes: &[cn::StoreItem],
        rewards: &BTreeMap<u32, u32>,
    ) -> Vec<OutboundPacket> {
        let mut out = Vec::new();
        let (updated, removed): (Vec<_>, _) = changes
            .iter()
            .cloned()
            .partition(|item| item.material.as_ref().is_some_and(|material| material.count > 0));
        let props: HashMap<_, _> = changes
            .iter()
            .filter_map(|item| {
                let currency = catalog
                    .currencies
                    .values()
                    .find(|currency| currency.item_id == item.item_id)?;
                let value = i64::from(item.material.as_ref()?.count);
                Some((
                    currency.property,
                    cn::PlayerProperty {
                        kind: currency.property,
                        integer: value,
                        value,
                    },
                ))
            })
            .collect();
        if !props.is_empty() {
            out.push(OutboundPacket::encode(
                bf::PLAYER_PROP_NOTIFY,
                &bf::PlayerPropNotify { prop_map: props },
            ));
        }
        for batch in updated.chunks(16) {
            out.push(OutboundPacket::encode(
                cn::STORE_CHANGE_NOTIFY,
                &cn::StoreChange {
                    store: 1,
                    items: batch.to_vec(),
                },
            ));
        }
        for batch in removed.chunks(256) {
            out.push(OutboundPacket::encode(
                cn::STORE_DELETE_NOTIFY,
                &cn::StoreDelete {
                    store: 1,
                    guids: batch.iter().map(|item| item.guid).collect(),
                },
            ));
        }
        if !rewards.is_empty() {
            out.push(OutboundPacket::encode(
                ef::ITEM_ADD_HINT_NOTIFY,
                &ef::ItemAddHintNotify {
                    reason: catalog.action_reason,
                    item_list: changes
                        .iter()
                        .filter_map(|item| {
                            Some(ef::ItemHint {
                                item_id: item.item_id,
                                count: *rewards.get(&item.item_id)?,
                                guid: item.guid,
                                is_new: false,
                            })
                        })
                        .collect(),
                    ..Default::default()
                },
            ));
        }
        out
    }

    pub(super) fn apply_inventory(
        state: &mut BasicFeatureState,
        _uid: u32,
        inventory: &BTreeMap<u64, cn::StoreItem>,
        catalog: &ShopsResources,
        costs: BTreeMap<u32, u32>,
        rewards: &BTreeMap<u32, u32>,
    ) -> Result<Vec<OutboundPacket>, i32> {
        let mut counts = BTreeMap::new();
        for (id, cost) in costs {
            let count = bag_count(state, inventory, id)
                .checked_sub(cost)
                .ok_or(catalog.errors.insufficient)?;
            counts.insert(id, count);
        }
        for (&id, &quantity) in rewards {
            let count = counts.entry(id).or_insert_with(|| bag_count(state, inventory, id));
            let limit = if catalog.currencies.values().any(|currency| currency.item_id == id) {
                u32::MAX
            } else {
                astralia_protocol::resource::catalogs::items::profile_stack_limit(id)
                    .filter(|_| !astralia_protocol::resource::catalogs::items::is_unpresentable(id))
                    .ok_or_else(|| catalog.errors.unavailable)?
            };
            *count = count
                .checked_add(quantity)
                .filter(|&next| next <= limit)
                .ok_or(catalog.errors.limit)?;
        }
        let mut changes = Vec::new();
        for (item_id, count) in counts {
            let guid = bag_entry(inventory, item_id).map_or_else(|| super::stack_key(item_id), |entry| entry.guid);
            state.item_count_overrides.insert(item_id, count);
            state.shop_material_ids.insert(item_id);
            if count == 0 {
                state.deleted_item_guids.insert(guid);
            } else {
                state.deleted_item_guids.remove(&guid);
            }
            changes.push(cn::StoreItem {
                guid,
                item_id,
                material: Some(cn::MaterialItem { count }),
                equipment: None,
                beyond_material: None,
                facility: None,
                furniture: None,
                tps_weapon: None,
            });
        }
        let out = store_notifications(catalog, &changes, rewards);
        state.pending_shop_inventory.extend(changes);
        Ok(out)
    }

    fn recharge_product_id(request: &ef::RechargeReq) -> Option<&str> {
        let candidates = [
            request.product_id_entry.as_ref().map(|row| row.product_id.as_str()),
            request.card_product.as_ref().map(|row| row.product_id.as_str()),
            request.mcoin_product.as_ref().map(|row| row.product_id.as_str()),
        ];
        let mut candidates = candidates.into_iter().flatten().filter(|id| !id.is_empty());
        let product_id = candidates.next()?;
        candidates.all(|id| id == product_id).then_some(product_id)
    }

    fn recharge(
        state: &mut BasicFeatureState,
        ctx: &BasicFeatureContext<'_>,
        catalog: &ShopsResources,
        product_id: &str,
        now: u32,
    ) -> Result<Vec<OutboundPacket>, i32> {
        let (Some(mora), Some(crystal)) = (catalog.currencies.get("scoin"), catalog.currencies.get("mcoin"))
        else {
            return Err(catalog.errors.unavailable);
        };
        let active = || {
            catalog
                .shops
                .iter()
                .filter(|shop| shop.local_mora_goods || window_is_open(now, shop.begin_time, shop.end_time))
        };
        let crystals = active()
            .flat_map(|shop| &shop.mcoin_products)
            .find(|row| row.product_id == product_id);
        let card = active()
            .flat_map(|shop| &shop.card_products)
            .find(|row| row.product_id == product_id);
        let mut product = state.recharge_products.get(product_id).cloned().unwrap_or_default();
        let day = recharge_day(catalog, now);
        let mut daily_reward = None;
        let mut rewards = BTreeMap::new();
        match (crystals, card) {
            (Some(row), None) if !row.price_tier.is_empty() && row.mcoin_base > 0 => {
                let bonus = if product.purchases == 0 {
                    row.mcoin_first
                } else {
                    row.mcoin_non_first
                };
                let amount = row.mcoin_base.checked_add(bonus).ok_or(catalog.errors.limit)?;
                rewards.insert(crystal.item_id, amount);
            }
            (None, Some(row)) if !row.price_tier.is_empty() && row.days > 0 && row.hcoin_per_day > 0 => {
                let primogem = catalog.currencies.get("hcoin").ok_or(catalog.errors.unavailable)?;
                product.expiry_day = product
                    .expiry_day
                    .max(day)
                    .checked_add(i64::from(row.days))
                    .ok_or(catalog.errors.limit)?;
                if row.mcoin_base > 0 {
                    rewards.insert(crystal.item_id, row.mcoin_base);
                }
                if product.last_reward_day != Some(day) {
                    product.last_reward_day = Some(day);
                    rewards.insert(primogem.item_id, row.hcoin_per_day);
                    daily_reward = Some(row.hcoin_per_day);
                }
            }
            _ => return Err(catalog.errors.unknown_goods),
        }
        product.purchases = product.purchases.checked_add(1).ok_or(catalog.errors.limit)?;
        let active_days = u32::try_from((product.expiry_day - day).max(0)).map_err(|_| catalog.errors.limit)?;
        let Some(config_id) = catalog.checkout_configs.get(product_id).copied().filter(|id| *id != 0) else {
            return Err(catalog.errors.unavailable);
        };
        let mut out = apply_inventory(
            state,
            ctx.uid,
            ctx.inventory,
            catalog,
            BTreeMap::from([(mora.item_id, LOCAL_SHOP_PRICE_MORA)]),
            &rewards,
        )?;
        state.recharge_products.insert(product_id.to_owned(), product);
        out.push(OutboundPacket::encode(
            ef::ORDER_FINISH_NOTIFY,
            &ef::OrderFinishNotify {
                config_id,
                product_id: product_id.to_owned(),
                card_product_remain_days: active_days,
                item_list: rewards
                    .iter()
                    .map(|(&item_id, &count)| bf::ItemParam { item_id, count })
                    .collect(),
            },
        ));
        if let Some(hcoin) = daily_reward {
            out.push(OutboundPacket::encode(
                ef::CARD_PRODUCT_REWARD_NOTIFY,
                &ef::CardProductRewardNotify {
                    product_id: product_id.to_owned(),
                    remain_days: active_days.saturating_sub(1),
                    hcoin,
                },
            ));
        }
        Ok(out)
    }

    pub(crate) fn collect_card_rewards(
        state: &mut BasicFeatureState,
        uid: u32,
        inventory: &BTreeMap<u64, cn::StoreItem>,
        now_ms: u64,
    ) -> Vec<OutboundPacket> {
        if state.recharge_products.is_empty() {
            return Vec::new();
        }
        let resources = cn::profile_resources::loaded();
        let Some(catalog) = resources.as_ref().and_then(|r| r.shops.as_ref()) else {
            return Vec::new();
        };
        let Some(primogem) = catalog.currencies.get("hcoin") else {
            return Vec::new();
        };
        let day = recharge_day(catalog, u32::try_from(now_ms / 1_000).unwrap_or(u32::MAX));
        let mut out = Vec::new();
        for row in catalog.shops.iter().flat_map(|shop| &shop.card_products) {
            let Some(product) = state.recharge_products.get(&row.product_id).filter(|product| {
                product.expiry_day > day && product.last_reward_day.is_none_or(|last| last < day)
            }) else {
                continue;
            };
            if row.hcoin_per_day == 0 {
                continue;
            }
            let remain_days = u32::try_from(product.expiry_day - day - 1).unwrap_or(u32::MAX);
            match apply_inventory(
                state,
                uid,
                inventory,
                catalog,
                BTreeMap::new(),
                &BTreeMap::from([(primogem.item_id, row.hcoin_per_day)]),
            ) {
                Ok(updates) => {
                    if let Some(product) = state.recharge_products.get_mut(&row.product_id) {
                        product.last_reward_day = Some(day);
                    }
                    out.extend(updates);
                    out.push(OutboundPacket::encode(
                        ef::CARD_PRODUCT_REWARD_NOTIFY,
                        &ef::CardProductRewardNotify {
                            product_id: row.product_id.clone(),
                            remain_days,
                            hcoin: row.hcoin_per_day,
                        },
                    ));
                }
                Err(_retcode) => (),
            }
        }
        out
    }

    fn purchase(
        state: &mut BasicFeatureState,
        ctx: &BasicFeatureContext<'_>,
        catalog: &ShopsResources,
        requests: impl IntoIterator<Item = (u32, u32, Option<u32>)>,
        now: u32,
    ) -> Result<(Vec<OutboundPacket>, Vec<bf::BuyGoodsParam>), i32> {
        let mut costs = BTreeMap::new();
        let mut rewards = BTreeMap::new();
        let mut stock = BTreeMap::<_, Stock>::new();
        let mut confirmed = Vec::new();
        for (shop_type, buy_count, goods_id) in requests {
            if buy_count == 0 {
                return Err(catalog.errors.invalid_count);
            }
            let goods_id = goods_id.ok_or(catalog.errors.unknown_goods)?;
            let shop = shop_entry(catalog, shop_type, now).ok_or(catalog.errors.unknown_shop)?;
            let row = shop
                .goods
                .iter()
                .find(|entry| entry.goods_id == goods_id)
                .ok_or(catalog.errors.unknown_goods)?;
            if !shop.local_mora_goods
                && activity_sheets(catalog, shop_type, ctx.activity_window, now).is_some_and(|sheets| {
                    sheets.is_empty()
                        || (row.secondary_sheet_id != 0
                            && !sheets.iter().any(|sheet| sheet.sheet_id == row.secondary_sheet_id))
                })
            {
                return Err(catalog.errors.unavailable);
            }
            let mut goods =
                goods_packet(state, catalog, shop, row, now, ctx.shop_quests).ok_or(catalog.errors.unavailable)?;
            let level = astralia_protocol::values::SANDBOX_PLAYER_LEVEL;
            if !shop.local_mora_goods
                && (level < row.min_level
                    || (row.max_level != 0 && level > row.max_level)
                    || !meets_condition(state, catalog, shop, row, now, ctx.shop_quests))
            {
                return Err(catalog.errors.conditions);
            }
            let entry = stock.entry((shop_type, goods_id)).or_insert(Stock {
                shop_type,
                goods_id,
                refresh_time: goods.next_refresh_time,
                count: goods.bought_num,
            });
            entry.count = entry
                .count
                .checked_add(buy_count)
                .filter(|&count| goods.buy_limit == 0 || count <= goods.buy_limit)
                .ok_or(catalog.errors.limit)?;
            goods.bought_num = entry.count;
            for (name, amount) in [
                ("scoin", goods.scoin),
                ("hcoin", goods.hcoin),
                ("mcoin", goods.mcoin),
                ("beyond_mcoin", goods.beyond_mcoin),
            ] {
                if amount == 0 {
                    continue;
                }
                let currency = catalog.currencies.get(name).ok_or_else(|| catalog.errors.unavailable)?;
                add_total(&mut costs, currency.item_id, amount, buy_count).ok_or(catalog.errors.invalid_count)?;
            }
            for item in &goods.cost_item_list {
                add_total(&mut costs, item.item_id, item.count, buy_count).ok_or(catalog.errors.invalid_count)?;
            }
            let reward = goods.goods_item.as_ref().ok_or(catalog.errors.unknown_goods)?;
            add_total(&mut rewards, reward.item_id, reward.count, buy_count)
                .ok_or(catalog.errors.invalid_count)?;
            confirmed.push(bf::BuyGoodsParam {
                shop_type,
                buy_count,
                goods: Some(goods),
            });
        }
        if confirmed.is_empty() {
            return Err(catalog.errors.invalid_count);
        }
        for result in &mut confirmed {
            if let Some(goods) = result.goods.as_mut() {
                goods.bought_num = stock[&(result.shop_type, goods.goods_id)].count;
            }
        }
        let out = apply_inventory(state, ctx.uid, ctx.inventory, catalog, costs, &rewards)?;
        state.shop_bought.extend(stock);
        Ok((out, confirmed))
    }

    pub(crate) fn uses_quest_context(cmd: u16) -> bool {
        matches!(
            cmd,
            bf::GET_SHOP_REQ | bf::GET_SHOP_BATCH_REQ | bf::BUY_GOODS_REQ | bf::BATCH_BUY_GOODS_REQ
        )
    }

    pub(super) fn handle(
        state: &mut BasicFeatureState,
        ctx: &BasicFeatureContext<'_>,
        cmd: u16,
        body: &[u8],
    ) -> Option<Vec<OutboundPacket>> {
        if !matches!(
            cmd,
            bf::GET_SHOPMALL_DATA_REQ
                | bf::GET_SHOP_REQ
                | bf::GET_SHOP_BATCH_REQ
                | bf::GET_ACTIVITY_SHOP_SHEET_INFO_REQ
                | bf::BUY_GOODS_REQ
                | bf::BATCH_BUY_GOODS_REQ
                | ef::MCOIN_EXCHANGE_HCOIN_REQ
                | ef::RECHARGE_REQ
        ) {
            return None;
        }
        let resources = cn::profile_resources::loaded();
        let catalog = resources.as_ref().and_then(|profile| profile.shops.as_ref());
        let now = u32::try_from(ctx.now_ms / 1000).unwrap_or(u32::MAX);

        let unknown_shop = catalog.map_or(-1, |catalog| catalog.errors.unknown_shop);
        let mut out = Vec::new();
        match cmd {
            bf::GET_SHOPMALL_DATA_REQ => {
                let mut reply = bf::GetShopmallDataRsp {
                    retcode: unknown_shop,
                    ..Default::default()
                };
                if let Ok(req) = bf::GetShopmallDataReq::decode(body) {
                    reply.shop_type = req.shop_type;
                    reply.param = req.param;
                    if let Some(catalog) = catalog {
                        reply.shop_type_list = catalog
                            .entrances
                            .iter()
                            .filter(|entry| shop_entry(catalog, entry.shop_type, now).is_some())
                            .map(|entry| entry.shop_type)
                            .collect();
                        reply.retcode = 0;
                    }
                }
                out.push(OutboundPacket::encode(bf::GET_SHOPMALL_DATA_RSP, &reply));
            }
            bf::GET_SHOP_REQ => {
                let mut reply = bf::GetShopRsp {
                    retcode: unknown_shop,
                    ..Default::default()
                };
                if let Ok(req) = bf::GetShopReq::decode(body) {
                    reply.shop_type = req.shop_type;
                    reply.shop = catalog.and_then(|catalog| {
                        browse(state, catalog, req.shop_type, now, ctx.activity_window, ctx.shop_quests)
                    });
                    if reply.shop.is_some() {
                        reply.retcode = 0;
                    }
                }
                out.push(OutboundPacket::encode(bf::GET_SHOP_RSP, &reply));
            }
            bf::GET_SHOP_BATCH_REQ => {
                let mut reply = bf::GetShopBatchRsp {
                    retcode: unknown_shop,
                    ..Default::default()
                };
                if let (Some(catalog), Ok(req)) = (catalog, bf::GetShopBatchReq::decode(body)) {
                    let mut seen = std::collections::BTreeSet::new();
                    reply.shop_list = req
                        .shop_type_list
                        .into_iter()
                        .filter(|id| seen.insert(*id))
                        .filter_map(|id| browse(state, catalog, id, now, ctx.activity_window, ctx.shop_quests))
                        .collect();
                    if !reply.shop_list.is_empty() {
                        reply.retcode = 0;
                    }
                }
                out.push(OutboundPacket::encode(bf::GET_SHOP_BATCH_RSP, &reply));
            }
            bf::GET_ACTIVITY_SHOP_SHEET_INFO_REQ => {
                let mut reply = bf::GetActivityShopSheetInfoRsp {
                    retcode: unknown_shop,
                    ..Default::default()
                };
                if let (Some(catalog), Ok(req)) = (catalog, bf::GetActivityShopSheetInfoReq::decode(body)) {
                    reply.shop_type = req.shop_type;
                    if let Some(sheets) = activity_sheets(catalog, req.shop_type, ctx.activity_window, now) {
                        reply.sheet_info_list = sheets;
                        if !reply.sheet_info_list.is_empty() {
                            reply.retcode = 0;
                        }
                    }
                }
                out.push(OutboundPacket::encode(bf::GET_ACTIVITY_SHOP_SHEET_INFO_RSP, &reply));
            }
            bf::BUY_GOODS_REQ => {
                let mut reply = bf::BuyGoodsRsp {
                    retcode: unknown_shop,
                    ..Default::default()
                };
                if let (Some(catalog), Ok(req)) = (catalog, bf::BuyGoodsReq::decode(body)) {
                    reply.shop_type = req.shop_type;
                    let request = (req.shop_type, req.buy_count, req.goods.map(|goods| goods.goods_id));
                    match purchase(state, ctx, catalog, [request], now) {
                        Ok((updates, confirmed)) => {
                            reply.retcode = 0;
                            reply.buy_count = req.buy_count;
                            reply.goods_list = confirmed.into_iter().filter_map(|item| item.goods).collect();
                            out = updates;
                        }
                        Err(error) => reply.retcode = error,
                    }
                }
                out.push(OutboundPacket::encode(bf::BUY_GOODS_RSP, &reply));
            }
            bf::BATCH_BUY_GOODS_REQ => {
                let mut reply = bf::BatchBuyGoodsRsp {
                    retcode: unknown_shop,
                    ..Default::default()
                };
                if let (Some(catalog), Ok(req)) = (catalog, bf::BatchBuyGoodsReq::decode(body)) {
                    reply.shop_type = req.shop_type;
                    reply.batch_buy_id = req.batch_buy_id;
                    let requests = req.buy_goods_list.into_iter().map(|item| {
                        (
                            if item.shop_type == 0 {
                                req.shop_type
                            } else {
                                item.shop_type
                            },
                            item.buy_count,
                            item.goods.map(|goods| goods.goods_id),
                        )
                    });
                    match purchase(state, ctx, catalog, requests, now) {
                        Ok((updates, confirmed)) => {
                            reply.retcode = 0;
                            reply.goods_list = confirmed.iter().filter_map(|item| item.goods.clone()).collect();
                            reply.buy_goods_list = confirmed;
                            out = updates;
                        }
                        Err(error) => reply.retcode = error,
                    }
                }
                out.push(OutboundPacket::encode(bf::BATCH_BUY_GOODS_RSP, &reply));
            }
            ef::RECHARGE_REQ => {
                let mut reply = ef::RechargeRsp {
                    retcode: unknown_shop,
                    ..Default::default()
                };
                if let Some(catalog) = catalog
                    && let Ok(request) = ef::RechargeReq::decode(body)
                {
                    if let Some(product_id) = recharge_product_id(&request) {
                        match recharge(state, ctx, catalog, product_id, now) {
                            Ok(updates) => {
                                reply.retcode = 0;
                                reply.product_id = product_id.to_owned();
                                out = updates;
                            }
                            Err(error) => reply.retcode = error,
                        }
                    } else {
                        reply.retcode = catalog.errors.unknown_goods;
                    }
                }
                out.insert(0, OutboundPacket::encode(ef::RECHARGE_RSP, &reply));
            }
            ef::MCOIN_EXCHANGE_HCOIN_REQ => {
                let mut reply = ef::McoinExchangeHcoinRsp {
                    retcode: unknown_shop,
                    ..Default::default()
                };
                if let (Some(catalog), Ok(req)) = (catalog, ef::McoinExchangeHcoinReq::decode(body)) {
                    reply.retcode = catalog.errors.invalid_count;
                    if req.hcoin > 0
                        && req.hcoin == req.mcoin_cost
                        && let (Some(source), Some(target)) =
                            (catalog.currencies.get("mcoin"), catalog.currencies.get("hcoin"))
                    {
                        match apply_inventory(
                            state,
                            ctx.uid,
                            ctx.inventory,
                            catalog,
                            BTreeMap::from([(source.item_id, req.mcoin_cost)]),
                            &BTreeMap::from([(target.item_id, req.hcoin)]),
                        ) {
                            Ok(updates) => {
                                reply.retcode = 0;
                                reply.hcoin = req.hcoin;
                                reply.mcoin_cost = req.mcoin_cost;
                                out = updates;
                            }
                            Err(error) => reply.retcode = error,
                        }
                    }
                }
                out.push(OutboundPacket::encode(ef::MCOIN_EXCHANGE_HCOIN_RSP, &reply));
            }
            _ => unreachable!(),
        }
        Some(out)
    }
}

pub(crate) use shops::uses_quest_context as shop_uses_quest_context;
pub(crate) use shops::{collect_card_rewards, shop_sdk_routes};

const MAX_SHOW_AVATARS: usize = 12;
const MAX_SHOW_NAMECARDS: usize = 12;
const MAX_CHAT_EMOJIS: usize = 2048;
const MAX_TEXT_BYTES: usize = 128;
const WIDGET_QUICK_SLOTS: usize = 4;
const RET_PLAYER_NOT_EXIST: i32 = 7002;
const RET_WIDGET_NOT_SET_QUICK_USE: i32 = 689;
const RET_NOT_SUPPORT_ITEM: i32 = 638;

pub(crate) const fn artifact_main_stat_weight(priority: usize) -> u32 {
    match priority {
        0 => 600,
        1 => 250,
        2 => 100,
        _ => 50,
    }
}

pub(crate) fn artifact_recommendation_depot(avatar: u32, element: u32) -> Option<u32> {
    let element = match element {
        1 => "Fire",
        2 => "Water",
        3 => "Grass",
        4 => "Electric",
        5 => "Ice",
        7 => "Wind",
        8 => "Rock",
        _ => return None,
    };
    astralia_protocol::resource::catalogs::cached_avatars()?
        .get(avatar)?
        .variant_for_element(element)
        .map(|variant| variant.base.skill_depot)
}

pub(crate) fn artifact_recommendation_mains<'a>(
    rec: Option<&'a cn::profile_resources::ArtifactRecommendEntry>,
    set_pieces: &BTreeMap<u32, [u32; 5]>,
    catalog: &'a astralia_protocol::resource::artifacts::Catalog,
) -> [(u32, &'a [u32]); 5] {
    let fixed_main = |slot: usize| {
        let piece_main = |pieces: &[u32; 5]| {
            let item = pieces[slot - 1];
            catalog
                .definitions
                .iter()
                .find(|row| row.0 == item && row.3 as usize == slot)
                .map(|row| std::slice::from_ref(&row.1))
        };
        rec.into_iter()
            .flat_map(|entry| &entry.sets)
            .filter_map(|set_id| set_pieces.get(set_id))
            .chain(set_pieces.values())
            .find_map(piece_main)
            .unwrap_or_default()
    };
    [
        (1, fixed_main(1)),
        (2, fixed_main(2)),
        (3, rec.map_or(&[], |entry| entry.sands.as_slice())),
        (4, rec.map_or(&[], |entry| entry.goblet.as_slice())),
        (5, rec.map_or(&[], |entry| entry.circlet.as_slice())),
    ]
}

pub(crate) fn artifact_quick_equip_weights(
    _avatar_id: u32,
    mains: &[(u32, &[u32])],
    options: &[(u32, u32, u32, f32)],
) -> HashMap<u32, HashMap<u32, u32>> {
    mains
        .iter()
        .filter_map(|&(slot, main_ids)| {
            let mut weights = HashMap::new();
            for (priority, &main_id) in main_ids.iter().enumerate() {
                match options.iter().find(|row| row.1 == main_id) {
                    Some(&(_, _, fight_prop, _)) if fight_prop != 0 => {
                        weights
                            .entry(fight_prop)
                            .or_insert_with(|| artifact_main_stat_weight(priority));
                    }
                    _ => (),
                }
            }
            (!weights.is_empty()).then_some((slot, weights))
        })
        .collect()
}

pub(crate) fn artifact_recommendation_sets(
    rec: &cn::profile_resources::ArtifactRecommendEntry,
    inventory: Option<(&BTreeMap<u64, cn::StoreItem>, &[(u32, &[u32])])>,
) -> Vec<HashMap<u32, u32>> {
    let mut plans = Vec::new();
    if rec.set_plans.is_empty() {
        for &set in &rec.sets {
            plans.push(HashMap::from([(set, 4)]));
        }
        for (index, &first) in rec.sets.iter().enumerate() {
            for &second in &rec.sets[index + 1..] {
                if first != second {
                    plans.push(HashMap::from([(first, 2), (second, 2)]));
                }
            }
        }
    } else {
        for plan in &rec.set_plans {
            match plan.as_slice() {
                &[set] => plans.push(HashMap::from([(set, 4)])),
                &[first, second] if first != second => plans.push(HashMap::from([(first, 2), (second, 2)])),
                _ => {}
            }
        }
    }
    if let Some((inventory, mains)) = inventory.filter(|(items, _)| !items.is_empty()) {
        let mut slots = HashMap::<u32, u8>::new();
        let mut preferred_slots = HashMap::<u32, u8>::new();
        for item in inventory.values() {
            if let Some(relic) = item.equipment.as_ref().and_then(|item| item.reliquary.as_ref())
                && let Some((set, slot @ 1..=5)) =
                    astralia_protocol::resource::catalogs::artifact_sets::piece_identity(item.item_id)
            {
                let bit = 1 << (slot - 1);
                *slots.entry(set).or_default() |= bit;
                if mains
                    .iter()
                    .any(|(kind, props)| *kind == slot && props.contains(&relic.main_prop))
                {
                    *preferred_slots.entry(set).or_default() |= bit;
                }
            }
        }
        let mut feasible: Vec<_> = plans
            .iter()
            .filter(|plan| artifact_plan_fits(plan, &slots))
            .cloned()
            .collect();
        if !feasible.is_empty() {
            feasible.sort_by_key(|plan| !artifact_plan_fits(plan, &preferred_slots));
            return feasible;
        }
    }
    plans
}

fn artifact_plan_fits(plan: &HashMap<u32, u32>, slots: &HashMap<u32, u8>) -> bool {
    let mut candidates = plan
        .iter()
        .map(|(set, &count)| (slots.get(set).copied().unwrap_or_default(), count));
    let Some((first, first_count)) = candidates.next() else {
        return false;
    };
    let Some((second, second_count)) = candidates.next() else {
        return first.count_ones() >= first_count;
    };
    first.count_ones() >= first_count
        && second.count_ones() >= second_count
        && (first | second).count_ones() >= first_count + second_count
}

pub(crate) fn artifact_substat_priorities(
    rec: &cn::profile_resources::ArtifactRecommendEntry,
) -> (&[u32], &[u32]) {
    rec.substats.split_at(rec.substats.len().min(2))
}

#[derive(Debug, Clone)]
pub(crate) struct OutboundPacket {
    pub cmd_id: u16,
    pub body: Vec<u8>,
}

impl OutboundPacket {
    pub(crate) fn encode<M: Message>(cmd_id: u16, msg: &M) -> Self {
        Self {
            cmd_id,
            body: msg.encode_to_vec(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct BasicFeatureContext<'a> {
    pub uid: u32,
    pub now_ms: u64,
    pub activity_window: Option<(u32, u32)>,
    pub shop_quests: &'a [u32],
    pub avatar_id: u32,
    pub active_avatar_entity: u32,
    pub player_position: cn::SceneVector,
    pub player_rotation: cn::SceneVector,
    pub profile_picture_id: u32,
    pub profile_frame_id: u32,
    pub name_card_id: u32,
    pub scene_id: u32,
    pub inventory: &'a BTreeMap<u64, cn::StoreItem>,
    pub avatar_entities: BTreeMap<u64, u32>,
}

#[derive(Debug, Clone)]
pub(crate) struct BasicFeatureState {
    sent_client_multi_list: bool,
    sent_synthesis_unlocks: bool,
    pub(crate) wish_art_installed: bool,
    pub(crate) synced_map_scenes: BTreeSet<u32>,
    pub dive_stamina: crate::game::dive_stamina::DiveStamina,
    pub saved_regional_gauges: Option<crate::game::snezhnaya_gauges::SavedRegionalGauges>,
    pub nickname: String,
    pub nickname_edited: bool,
    pub signature: String,
    pub birthday: Option<(u32, u32)>,
    pub is_show_avatar: bool,
    pub is_show_constellation_num: bool,
    pub show_avatar_ids: Vec<u32>,
    pub show_name_card_ids: Vec<u32>,
    pub friend_remarks: BTreeMap<u32, String>,
    pub map_marks: Vec<bf::MapMarkPoint>,
    pub(crate) quest_ability_instances: BTreeMap<u32, Vec<(u32, String)>>,
    pub(crate) journal_area: Option<(u32, u32)>,
    pub(crate) journal_visible: Option<(String, f32)>,
    pub open_states: BTreeMap<u32, u32>,
    pub avatar_flycloaks: BTreeMap<u64, u32>,
    pub avatar_costumes: BTreeMap<u64, u32>,
    pub avatar_ornaments: BTreeMap<u32, u32>,
    pub team_names: BTreeMap<u32, String>,
    pub teams: HashMap<u32, cn::AvatarTeamProbe>,
    pub avatars: BTreeMap<u32, cn::AvatarProbe>,
    pub deleted_backup_teams: BTreeSet<u32>,
    equip_locks: BTreeSet<u64>,
    pub widget_slots: BTreeMap<i32, bf::WidgetSlotData>,
    pub chat_emojis: bf::ChatEmojiCollectionData,
    widget_quick_slots: Vec<u32>,
    pub background_active_widgets: BTreeSet<u32>,
    pub lunch_box_slots: BTreeMap<u32, u32>,
    pub placed_widget_gadgets: BTreeMap<u32, (u32, u32)>,
    pub next_widget_gadget_seq: u32,
    pub chat_language: astralia_core::replies::Language,
    pub uid_watermark: Option<String>,
    game_time: u32,
    game_clock_elapsed: std::time::Duration,
    game_clock_started: Option<std::time::Instant>,
    game_day_duration_ms: u64,
    pub world_level: u32,
    pub is_paused: bool,
    pub(crate) weather: crate::weather::Weather,
    scene_elapsed: std::time::Duration,
    scene_started: Option<std::time::Instant>,
    pub forge_queues: BTreeMap<u32, bf::ForgeQueueData>,
    learned_forge_ids: BTreeSet<u32>,
    pub next_forge_queue_id: u32,
    pub compound_queues: Vec<bf::CompoundQueueData>,
    pub claimed_promote_rewards: BTreeSet<(u64, u32)>,
    pub restored_preferences: bool,
    pub skill_levels: BTreeMap<(u64, u32), u32>,
    pub claimed_level_rewards: BTreeSet<u32>,
    pub claimed_fetter_rewards: BTreeSet<(u64, u32)>,
    pub avatar_weapon_skins: BTreeMap<u64, u32>,
    pub avatar_trace_effects: BTreeMap<u64, u32>,
    pub anchor_points: BTreeMap<u32, bf::AnchorPointData>,
    pub next_anchor_point_id: u32,
    pub anchor_point_entities: BTreeMap<u32, u32>,
    shop_bought: BTreeMap<(u32, u32), shops::Stock>,
    recharge_products: BTreeMap<String, shops::RechargeProductState>,
    pub shop_material_ids: BTreeSet<u32>,
    pub pending_shop_inventory: Vec<cn::StoreItem>,
    pub blacklist: BTreeSet<u32>,
    pub friend_enter_home_option: i32,
    pub offerings_level: BTreeMap<u32, u32>,
    pub claimed_investigation_rewards: BTreeSet<u32>,
    pub claimed_investigation_targets: BTreeSet<u32>,
    pub unlocked_personal_lines: BTreeSet<u32>,
    pub seated_chair: Option<(u32, u64)>,
    pub active_follow_widget_entity: Option<(u32, u32)>,
    pub pending_teleport: Option<(u32, f32, f32, f32)>,
    pub gcg_invitation: Option<GcgTavernInvitation>,
    pub spawned_scene_gadgets: BTreeMap<(u32, u32), u32>,
    pub sent_npc_groups: BTreeSet<u32>,
    pub last_gadget_sync_pos: Option<(u32, f32, f32, f32)>,
    pub active_follow_widget_name: Option<String>,
    pub battle_pass_level: u32,
    pub battle_pass_point: u32,
    pub battle_pass_plan: u32,
    pub battle_pass_claimed_missions: BTreeSet<u32>,
    pub battle_pass_taken_rewards: BTreeSet<(u32, u32, u32)>,
    pub read_push_tips: BTreeSet<u32>,
    shown_push_tips: BTreeSet<u32>,
    pub chat_history: Vec<SavedChatEntry>,
    pub deleted_item_guids: BTreeSet<u64>,
    pub crafted_reliquaries: BTreeMap<u64, cn::StoreItem>,
    pub item_count_overrides: BTreeMap<u32, u32>,
    pub pending_material_grants: Vec<(u32, u32)>,
    pending_tree_pickups: Vec<PendingTreePickup>,
    pub anecdote_finished: BTreeSet<u32>,
    pub anecdote_wished_npc: u32,
    pub anecdote_claimed_rewards: BTreeSet<u32>,
    pub expeditions: HashMap<u64, bf::AvatarExpeditionInfo>,
    pub avatar_extra_levels: BTreeMap<u32, u32>,
    pub avatar_promote_levels: BTreeMap<u32, u32>,
    pub avatar_levels: BTreeMap<u32, u32>,
    pub avatar_exp: BTreeMap<u32, u32>,
    pub saved_elemental_energy: Vec<crate::game::energy::SavedElementalEnergy>,
    pub city_levels: BTreeMap<u32, u32>,
    reputation_dialogue_city: Option<u32>,
    pub taken_reputation_levels: BTreeMap<u32, BTreeSet<u32>>,
    pub taken_reputation_explores: BTreeMap<u32, BTreeSet<u32>>,
    pub taken_reputation_quests: BTreeMap<u32, BTreeSet<u32>>,
    pub accepted_reputation_requests: BTreeMap<u32, BTreeSet<u32>>,
    pub focused_avatars: BTreeSet<u64>,
    pub starred_reliquaries: BTreeSet<u64>,
    pub gcg_card_faces: BTreeMap<u32, u32>,
    pub gcg_deck_names: BTreeMap<u32, String>,
    gcg_decks: BTreeMap<u32, bf::GCGDSDeckData>,
    reliquary_filters: BTreeMap<(u32, u32, u32), ef::ReliquaryWearCustomData>,
    relic_side_filters: Vec<bf::Uint32Pair>,
    music_game_settings: Option<ef::MusicGameBookSettings>,
    pub gcg_favorite_replays: BTreeSet<u32>,
    pub role_combat_rent_avatars: Vec<u32>,
    pub home_blueprint_copy_opts: BTreeMap<u32, bool>,
    home_blueprint_friend_options: Option<bf::HomeSetBlueprintFriendOptionReq>,
    deleted_blueprint_slots: BTreeSet<u32>,
    seen_home_modules: BTreeSet<u32>,
    music_game_mods: Vec<u32>,
    pub starred_foods: BTreeSet<u32>,
    pub daily_task_filter_city: u32,
    daily_task_board: Option<SavedDailyTaskBoard>,
    pub(crate) mare_completed: BTreeSet<u32>,
    pub(crate) mare_respawn: BTreeMap<u32, u64>,
    pub(crate) legend_locations: BTreeMap<u32, cn::profile_resources::LegendLocation>,
    mare_claimed: BTreeSet<u32>,
    daily_score_claim_day: Option<u64>,
    daily_paid_tasks: Option<SavedDailyPaidTasks>,
    daily_attendance: Option<SavedDailyAttendance>,
    gcg_duel: Option<crate::gcg::GcgDuelSession>,
    gcg_next_game_uid: u32,
    pub gcg_weekly_guests: Vec<bf::GcgTavernNpcInfo>,
    pub gcg_active_invite: Option<GcgTavernInvitation>,
    pub active_blossoms: Vec<ActiveBlossomCamp>,
    pub world_boss_chests: BTreeMap<u32, ActiveWorldBossChest>,
    pub weekly_boss_claims: BTreeMap<u32, u64>,
    completed_blossom_camps: BTreeSet<u32>,
    pub(crate) blossom_placement_catalog:
        Option<std::sync::Arc<astralia_protocol::resource::world_placements::Catalog>>,
    blossom_resin: Option<SavedBlossomResin>,
    ugc_music_allow_import: BTreeMap<i32, bool>,
    activity_social_public: BTreeMap<(u32, u32), bool>,
    pub widget_settings: BTreeMap<u32, u32>,
    pub active_fishing_pool_id: u32,
    pub active_fish_id: u32,
    pub next_crafted_guid: u64,
    pub ice_creature_type_gadgets: BTreeMap<u32, (u32, i32)>,
    pub placed_ice_creatures: BTreeMap<u32, ef::IceCreatureGadgetInfo>,
    pub next_ice_creature_seq: u32,
    pub ice_creature_rotations: BTreeMap<u32, cn::SceneVector>,
    pub extended: crate::extended_features::ExtendedFeatureState,
    pub beyond_hall: crate::beyond_hall::BeyondHallState,
    beyond_costume_sets: BTreeMap<(u64, u32), SavedBeyondCostumeSet>,
    equipped_wardrobe_styles: BTreeMap<u64, u32>,
    trial_wardrobe_slots: BTreeMap<u64, u32>,
    wardrobe_expressions: BTreeMap<u64, ef::BeyondSceneAvatarCosmeticUpdateNotify>,
    wardrobe_transfer_effect: u32,
}

impl Default for BasicFeatureState {
    fn default() -> Self {
        Self {
            sent_client_multi_list: false,
            sent_synthesis_unlocks: false,
            wish_art_installed: false,
            synced_map_scenes: BTreeSet::new(),
            dive_stamina: Default::default(),
            saved_regional_gauges: None,
            nickname: "Player".to_string(),
            nickname_edited: false,
            signature: "".to_string(),
            birthday: None,
            is_show_avatar: true,
            is_show_constellation_num: true,
            show_avatar_ids: vec![runtime_rules().traveler_girl],
            show_name_card_ids: vec![runtime_rules().name_card],
            friend_remarks: BTreeMap::new(),
            map_marks: Vec::new(),
            quest_ability_instances: BTreeMap::new(),
            journal_area: None,
            journal_visible: None,
            open_states: BTreeMap::new(),
            avatar_flycloaks: BTreeMap::new(),
            avatar_costumes: BTreeMap::new(),
            avatar_ornaments: BTreeMap::new(),
            team_names: BTreeMap::new(),
            teams: HashMap::new(),
            avatars: BTreeMap::new(),
            deleted_backup_teams: BTreeSet::new(),
            equip_locks: BTreeSet::new(),
            widget_slots: BTreeMap::new(),
            chat_emojis: bf::ChatEmojiCollectionData::default(),
            widget_quick_slots: vec![0; WIDGET_QUICK_SLOTS],
            background_active_widgets: BTreeSet::new(),
            lunch_box_slots: BTreeMap::new(),
            placed_widget_gadgets: BTreeMap::new(),
            next_widget_gadget_seq: 1,
            chat_language: Default::default(),
            uid_watermark: None,
            game_time: 480,
            game_clock_elapsed: std::time::Duration::ZERO,
            game_clock_started: None,
            game_day_duration_ms: 0,
            world_level: 9,
            is_paused: false,
            weather: Default::default(),
            scene_elapsed: std::time::Duration::ZERO,
            scene_started: None,
            forge_queues: BTreeMap::new(),
            learned_forge_ids: BTreeSet::new(),
            next_forge_queue_id: 1,
            compound_queues: Vec::new(),
            claimed_promote_rewards: BTreeSet::new(),
            restored_preferences: false,
            skill_levels: BTreeMap::new(),
            claimed_level_rewards: BTreeSet::new(),
            claimed_fetter_rewards: BTreeSet::new(),
            avatar_weapon_skins: BTreeMap::new(),
            avatar_trace_effects: BTreeMap::new(),
            anchor_points: BTreeMap::new(),
            next_anchor_point_id: 1,
            anchor_point_entities: BTreeMap::new(),
            shop_bought: BTreeMap::new(),
            recharge_products: BTreeMap::new(),
            shop_material_ids: BTreeSet::new(),
            pending_shop_inventory: Vec::new(),
            blacklist: BTreeSet::new(),
            friend_enter_home_option: 0,
            offerings_level: BTreeMap::new(),
            claimed_investigation_rewards: BTreeSet::new(),
            claimed_investigation_targets: BTreeSet::new(),
            unlocked_personal_lines: BTreeSet::new(),
            seated_chair: None,
            active_follow_widget_entity: None,
            pending_teleport: None,
            gcg_invitation: None,
            spawned_scene_gadgets: BTreeMap::new(),
            sent_npc_groups: BTreeSet::new(),
            last_gadget_sync_pos: None,
            active_follow_widget_name: None,
            battle_pass_level: 50,
            battle_pass_point: 0,
            battle_pass_plan: 1,
            battle_pass_claimed_missions: BTreeSet::new(),
            battle_pass_taken_rewards: BTreeSet::new(),
            read_push_tips: BTreeSet::new(),
            shown_push_tips: BTreeSet::new(),
            chat_history: Vec::new(),
            deleted_item_guids: BTreeSet::new(),
            crafted_reliquaries: BTreeMap::new(),
            item_count_overrides: BTreeMap::new(),
            pending_material_grants: Vec::new(),
            pending_tree_pickups: Vec::new(),
            anecdote_finished: BTreeSet::new(),
            anecdote_wished_npc: 0,
            anecdote_claimed_rewards: BTreeSet::new(),
            expeditions: HashMap::new(),
            avatar_extra_levels: BTreeMap::new(),
            avatar_promote_levels: BTreeMap::new(),
            avatar_levels: BTreeMap::new(),
            avatar_exp: BTreeMap::new(),
            saved_elemental_energy: Vec::new(),
            city_levels: BTreeMap::new(),
            reputation_dialogue_city: None,
            taken_reputation_levels: BTreeMap::new(),
            taken_reputation_explores: BTreeMap::new(),
            taken_reputation_quests: BTreeMap::new(),
            accepted_reputation_requests: BTreeMap::new(),
            focused_avatars: BTreeSet::new(),
            starred_reliquaries: BTreeSet::new(),
            gcg_card_faces: BTreeMap::new(),
            gcg_deck_names: BTreeMap::new(),
            gcg_decks: BTreeMap::new(),
            reliquary_filters: BTreeMap::new(),
            relic_side_filters: Vec::new(),
            music_game_settings: None,
            gcg_favorite_replays: BTreeSet::new(),
            role_combat_rent_avatars: Vec::new(),
            home_blueprint_copy_opts: BTreeMap::new(),
            home_blueprint_friend_options: None,
            deleted_blueprint_slots: BTreeSet::new(),
            seen_home_modules: BTreeSet::new(),
            music_game_mods: Vec::new(),
            starred_foods: BTreeSet::new(),
            daily_task_filter_city: 0,
            daily_task_board: None,
            mare_completed: BTreeSet::new(),
            mare_respawn: BTreeMap::new(),
            legend_locations: BTreeMap::new(),
            mare_claimed: BTreeSet::new(),
            daily_score_claim_day: None,
            daily_paid_tasks: None,
            daily_attendance: None,
            gcg_duel: None,
            gcg_next_game_uid: 1,
            gcg_weekly_guests: Vec::new(),
            gcg_active_invite: None,
            active_blossoms: Vec::new(),
            world_boss_chests: BTreeMap::new(),
            weekly_boss_claims: BTreeMap::new(),
            completed_blossom_camps: BTreeSet::new(),
            blossom_placement_catalog: None,
            blossom_resin: None,
            ugc_music_allow_import: BTreeMap::new(),
            activity_social_public: BTreeMap::new(),
            widget_settings: BTreeMap::new(),
            active_fishing_pool_id: 0,
            active_fish_id: 0,
            next_crafted_guid: 0x0001_0000_0000_1000,
            ice_creature_type_gadgets: BTreeMap::new(),
            placed_ice_creatures: BTreeMap::new(),
            next_ice_creature_seq: 1,
            ice_creature_rotations: BTreeMap::new(),
            extended: crate::extended_features::ExtendedFeatureState::default(),
            beyond_hall: crate::beyond_hall::BeyondHallState::default(),
            beyond_costume_sets: BTreeMap::new(),
            equipped_wardrobe_styles: BTreeMap::new(),
            trial_wardrobe_slots: BTreeMap::new(),
            wardrobe_expressions: BTreeMap::new(),
            wardrobe_transfer_effect: 0,
        }
    }
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct SavedFetterReward {
    #[prost(uint64, tag = "1")]
    avatar_guid: u64,
    #[prost(uint32, tag = "2")]
    fetter_level: u32,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct SavedBattlePassReward {
    #[prost(uint32, tag = "1")]
    pub unlock_status: u32,
    #[prost(uint32, tag = "2")]
    pub level: u32,
    #[prost(uint32, tag = "3")]
    pub reward_id: u32,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct SavedGachaWish {
    #[prost(uint32, tag = "1")]
    pub gacha_type: u32,
    #[prost(uint32, tag = "2")]
    pub schedule_id: u32,
    #[prost(uint32, tag = "3")]
    pub item_id: u32,
    #[prost(uint32, tag = "4")]
    pub progress: u32,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct SavedChatEntry {
    #[prost(uint32, tag = "1")]
    pub sender_uid: u32,
    #[prost(uint32, tag = "2")]
    pub target_uid: u32,
    #[prost(uint32, tag = "3")]
    pub time_sec: u32,
    #[prost(uint32, tag = "4")]
    pub sequence: u32,
    #[prost(string, tag = "5")]
    pub text: String,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct SavedBasicFeatures {
    #[prost(message, repeated, tag = "1")]
    map_marks: Vec<bf::MapMarkPoint>,
    #[prost(uint64, repeated, tag = "2")]
    equip_locks: Vec<u64>,
    #[prost(message, repeated, tag = "3")]
    widget_slots: Vec<bf::WidgetSlotData>,
    #[prost(uint32, repeated, tag = "4")]
    widget_quick_slots: Vec<u32>,
    #[prost(btree_map = "uint32, string", tag = "5")]
    team_names: BTreeMap<u32, String>,
    #[prost(string, optional, tag = "6")]
    nickname: Option<String>,
    #[prost(string, optional, tag = "7")]
    signature: Option<String>,
    #[prost(message, optional, tag = "8")]
    birthday: Option<bf::Birthday>,
    #[prost(message, optional, tag = "9")]
    showcase: Option<bf::UpdatePlayerShowAvatarListRsp>,
    #[prost(message, optional, tag = "10")]
    namecards: Option<bf::UpdatePlayerShowNameCardListRsp>,
    #[prost(btree_map = "uint32, string", tag = "11")]
    friend_remarks: BTreeMap<u32, String>,
    #[prost(message, optional, tag = "12")]
    chat_emojis: Option<bf::ChatEmojiCollectionData>,
    #[prost(uint32, repeated, tag = "13")]
    background_active_widgets: Vec<u32>,
    #[prost(btree_map = "uint32, uint32", tag = "14")]
    lunch_box_slots: BTreeMap<u32, u32>,
    #[prost(string, optional, tag = "15")]
    uid_watermark: Option<String>,
    #[prost(string, tag = "76")]
    chat_language: String,
    #[prost(uint32, optional, tag = "16")]
    game_time: Option<u32>,
    #[prost(uint32, optional, tag = "17")]
    world_level: Option<u32>,
    #[prost(btree_map = "uint64, uint32", tag = "18")]
    avatar_flycloaks: BTreeMap<u64, u32>,
    #[prost(btree_map = "uint64, uint32", tag = "19")]
    avatar_costumes: BTreeMap<u64, u32>,
    #[prost(btree_map = "uint32, uint32", tag = "75")]
    avatar_ornaments: BTreeMap<u32, u32>,
    #[prost(btree_map = "uint64, uint32", tag = "20")]
    avatar_weapon_skins: BTreeMap<u64, u32>,
    #[prost(btree_map = "uint64, uint32", tag = "21")]
    avatar_trace_effects: BTreeMap<u64, u32>,
    #[prost(message, repeated, tag = "22")]
    anchor_points: Vec<bf::AnchorPointData>,
    #[prost(uint32, repeated, tag = "23")]
    blacklist: Vec<u32>,
    #[prost(int32, optional, tag = "24")]
    friend_enter_home_option: Option<i32>,
    #[prost(btree_map = "uint32, uint32", tag = "25")]
    avatar_extra_levels: BTreeMap<u32, u32>,
    #[prost(btree_map = "uint32, uint32", tag = "26")]
    avatar_promote_levels: BTreeMap<u32, u32>,
    #[prost(btree_map = "uint32, uint32", tag = "27")]
    avatar_levels: BTreeMap<u32, u32>,
    #[prost(uint64, repeated, tag = "28")]
    starred_reliquaries: Vec<u64>,
    #[prost(uint64, repeated, tag = "29")]
    focused_avatars: Vec<u64>,
    #[prost(message, repeated, tag = "30")]
    claimed_fetter_rewards: Vec<SavedFetterReward>,
    #[prost(uint32, repeated, tag = "31")]
    starred_foods: Vec<u32>,
    #[prost(btree_map = "uint32, message", tag = "32")]
    gcg_decks: BTreeMap<u32, bf::GCGDSDeckData>,
    #[prost(btree_map = "uint32, string", tag = "33")]
    gcg_deck_names: BTreeMap<u32, String>,
    #[prost(message, repeated, tag = "34")]
    reliquary_filters: Vec<ef::ReliquaryWearCustomData>,
    #[prost(message, optional, tag = "35")]
    music_game_settings: Option<ef::MusicGameBookSettings>,
    #[prost(btree_map = "uint32, uint32", tag = "36")]
    gcg_card_faces: BTreeMap<u32, u32>,
    #[prost(uint32, optional, tag = "37")]
    battle_pass_plan: Option<u32>,
    #[prost(uint32, optional, tag = "38")]
    battle_pass_level: Option<u32>,
    #[prost(uint32, optional, tag = "39")]
    battle_pass_point: Option<u32>,
    #[prost(message, repeated, tag = "40")]
    battle_pass_taken_rewards: Vec<SavedBattlePassReward>,
    #[prost(uint32, optional, tag = "41")]
    anecdote_wished_npc: Option<u32>,
    #[prost(uint32, repeated, tag = "42")]
    anecdote_claimed_rewards: Vec<u32>,
    #[prost(message, repeated, tag = "43")]
    gacha_wishes: Vec<SavedGachaWish>,
    #[prost(message, repeated, tag = "44")]
    chat_history: Vec<SavedChatEntry>,
    #[prost(uint32, repeated, tag = "45")]
    read_push_tips: Vec<u32>,
    #[prost(uint64, repeated, tag = "46")]
    deleted_item_guids: Vec<u64>,
    #[prost(btree_map = "uint32, uint32", tag = "47")]
    item_count_overrides: BTreeMap<u32, u32>,
    #[prost(message, repeated, tag = "48")]
    ice_creature_type_gadgets: Vec<ef::IceCreatureTypeGadget>,
    #[prost(btree_map = "uint32, uint32", tag = "49")]
    open_states: BTreeMap<u32, u32>,
    #[prost(message, optional, tag = "50")]
    saved_regional_gauges: Option<crate::game::snezhnaya_gauges::SavedRegionalGauges>,
    #[prost(message, repeated, tag = "51")]
    placed_ice_creatures: Vec<ef::IceCreatureGadgetInfo>,
    #[prost(uint32, tag = "52")]
    next_ice_creature_seq: u32,
    #[prost(btree_map = "uint32, message", tag = "53")]
    ice_creature_rotations: BTreeMap<u32, cn::SceneVector>,
    #[prost(message, optional, tag = "54")]
    player_options: Option<SavedPlayerOptions>,
    #[prost(uint32, repeated, tag = "55")]
    learned_forge_ids: Vec<u32>,
    #[prost(map = "uint64, message", tag = "65")]
    expeditions: HashMap<u64, bf::AvatarExpeditionInfo>,
    #[prost(message, repeated, tag = "66")]
    crafted_reliquaries: Vec<cn::StoreItem>,
    #[prost(message, repeated, tag = "67")]
    shop_bought: Vec<shops::Stock>,
    #[prost(uint32, repeated, tag = "68")]
    shop_material_ids: Vec<u32>,
    #[prost(btree_map = "string, message", tag = "69")]
    recharge_products: BTreeMap<String, shops::RechargeProductState>,
    #[prost(btree_map = "uint32, uint32", tag = "70")]
    avatar_exp: BTreeMap<u32, u32>,
    #[prost(message, repeated, tag = "71")]
    saved_elemental_energy: Vec<crate::game::energy::SavedElementalEnergy>,
    #[prost(message, repeated, tag = "72")]
    relic_side_filters: Vec<bf::Uint32Pair>,
    #[prost(message, optional, tag = "73")]
    blossom_resin: Option<SavedBlossomResin>,
    #[prost(btree_map = "uint32, uint64", tag = "74")]
    weekly_boss_claims: BTreeMap<u32, u64>,
}

#[derive(Clone, PartialEq, Message)]
struct SavedBlossomResin {
    #[prost(uint32, tag = "1")]
    balance: u32,
    #[prost(uint64, tag = "2")]
    next_recharge_ms: u64,
    #[prost(int64, tag = "3")]
    purchase_day: i64,
    #[prost(uint32, tag = "4")]
    purchases: u32,
}

#[derive(Clone, PartialEq, Message)]
struct SavedPlayerOptions {
    #[prost(btree_map = "uint32, uint32", tag = "1")]
    widget_settings: BTreeMap<u32, u32>,
    #[prost(uint32, repeated, tag = "2")]
    music_game_mods: Vec<u32>,
    #[prost(uint32, tag = "3")]
    daily_task_filter_city: u32,
    #[prost(uint32, repeated, tag = "4")]
    seen_home_modules: Vec<u32>,
    #[prost(message, optional, tag = "5")]
    home_blueprint_friend_options: Option<bf::HomeSetBlueprintFriendOptionReq>,
    #[prost(btree_map = "uint32, bool", tag = "6")]
    home_blueprint_copy_opts: BTreeMap<u32, bool>,
    #[prost(uint32, repeated, tag = "7")]
    deleted_blueprint_slots: Vec<u32>,
    #[prost(btree_map = "int32, bool", tag = "8")]
    ugc_music_allow_import: BTreeMap<i32, bool>,
    #[prost(message, repeated, tag = "9")]
    activity_social_public: Vec<bf::SetActivitySocialPublicReq>,
    #[prost(message, optional, tag = "10")]
    stranger_chat_setting: Option<bf::StrangerChatSetting>,
    #[prost(btree_map = "uint32, message", tag = "11")]
    city_reputation: BTreeMap<u32, SavedCityReputation>,
    #[prost(uint32, tag = "12")]
    home_bgm_id: u32,
    #[prost(message, repeated, tag = "13")]
    fireworks_reforms: Vec<ef::FireworksReformData>,
    #[prost(message, optional, tag = "14")]
    fireworks_scheme: Option<ef::FireworksLaunchSchemeData>,
    #[prost(btree_map = "uint32, uint32", tag = "15")]
    week_active_selections: BTreeMap<u32, u32>,
    #[prost(btree_map = "uint32, message", tag = "16")]
    home_arrangements: BTreeMap<u32, ef::HomeSceneArrangementInfo>,
    #[prost(message, optional, tag = "17")]
    daily_task_board: Option<SavedDailyTaskBoard>,
    #[prost(uint64, optional, tag = "18")]
    daily_score_claim_day: Option<u64>,
    #[prost(message, optional, tag = "19")]
    daily_paid_tasks: Option<SavedDailyPaidTasks>,
    #[prost(message, optional, tag = "20")]
    daily_attendance: Option<SavedDailyAttendance>,
    #[prost(message, repeated, tag = "21")]
    beyond_costume_sets: Vec<SavedBeyondCostumeSet>,
    #[prost(btree_map = "uint32, message", tag = "22")]
    hall_archives: BTreeMap<u32, cn::beyond_hall::HallArchiveData>,
    #[prost(btree_map = "uint32, string", tag = "23")]
    hall_archive_covers: BTreeMap<u32, String>,
    #[prost(bool, tag = "24")]
    hall_archives_initialized: bool,
    #[prost(message, repeated, tag = "25")]
    owned_halls: Vec<crate::beyond_hall::SavedHall>,
    #[prost(uint64, tag = "26")]
    next_hall_sequence: u64,
    #[prost(bool, tag = "27")]
    hall_archives_use_swapped_fields: bool,
    #[prost(bool, tag = "28")]
    hall_archives_use_native_fields: bool,
    #[prost(btree_map = "uint64, uint32", tag = "29")]
    equipped_wardrobe_styles: BTreeMap<u64, u32>,
    #[prost(btree_map = "uint64, uint32", tag = "30")]
    trial_wardrobe_slots: BTreeMap<u64, u32>,
    #[prost(btree_map = "uint64, message", tag = "31")]
    wardrobe_expressions: BTreeMap<u64, ef::BeyondSceneAvatarCosmeticUpdateNotify>,
    #[prost(uint32, tag = "32")]
    wardrobe_transfer_effect: u32,
    #[prost(uint32, repeated, tag = "33")]
    mare_completed: Vec<u32>,
    #[prost(uint32, repeated, tag = "34")]
    mare_claimed: Vec<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct SavedBeyondCostumeSet {
    #[prost(uint64, tag = "1")]
    avatar_guid: u64,
    #[prost(uint32, tag = "2")]
    index: u32,
    #[prost(string, tag = "3")]
    name: String,
    #[prost(message, optional, tag = "4")]
    detail: Option<cn::BeyondCostumeSetInfo>,
    #[prost(bool, tag = "5")]
    native_parts: bool,
}
#[derive(Clone, PartialEq, Message)]
struct SavedDailyAttendance {
    #[prost(uint64, tag = "1")]
    day: u64,
    #[prost(uint32, tag = "2")]
    cur_progress: u32,
    #[prost(uint32, tag = "3")]
    claimed_slots: u32,
    #[prost(uint32, tag = "4")]
    long_term_points: u32,
    #[prost(uint32, tag = "5")]
    resin_remainder: u32,
}

#[derive(Clone, PartialEq, Message)]
struct SavedDailyPaidTasks {
    #[prost(uint64, tag = "1")]
    day: u64,
    #[prost(uint32, repeated, tag = "2")]
    tasks: Vec<u32>,
    #[prost(uint32, repeated, tag = "3")]
    pending: Vec<u32>,
    #[prost(uint32, repeated, tag = "4")]
    deferred: Vec<u32>,
}
#[derive(Clone, PartialEq, Message)]
struct SavedDailyTaskBoard {
    #[prost(uint64, tag = "1")]
    day: u64,
    #[prost(message, repeated, tag = "2")]
    tasks: Vec<ef::DailyTaskInfo>,
    #[prost(string, repeated, tag = "3")]
    counted_monsters: Vec<String>,
    #[prost(uint64, tag = "4")]
    revision: u64,
}

pub(crate) fn record_daily_monster_defeat(
    state: &mut BasicFeatureState,
    resources: &cn::profile_resources::ExtendedGameplayResources,
    now_ms: u64,
    player: &astralia_core::domain::PlayerSnapshot,
    placement: &astralia_protocol::resource::world_placements::Placement,
) -> Option<ef::WorldOwnerDailyTaskNotify> {
    let board = state.daily_task_board.as_ref()?;
    if board.day != daily_task_day(now_ms)
        || placement.scene != player.scene_id
        || placement.group == 0
        || placement.config == 0
        || placement.kind != astralia_protocol::resource::world_placements::Kind::Monster
    {
        return None;
    }
    let task = board
        .tasks
        .iter()
        .find(|task| {
            !task.is_finished
                && resources.daily_tasks.iter().any(|entry| {
                    if entry.task_id != task.daily_task_id
                        || entry.scene_id != player.scene_id
                        || entry.finish_type != "DAILY_FINISH_MONSTER_NUM"
                        || !entry.enter_distance.is_finite()
                        || entry.enter_distance <= 0.0
                    {
                        return false;
                    }
                    let groups = if entry.new_groups.is_empty() {
                        &entry.old_groups
                    } else {
                        &entry.new_groups
                    };
                    let Some([x, y, z]) = entry.position else {
                        return false;
                    };
                    groups.contains(&placement.group)
                        && (player.position.x - x).powi(2)
                            + (player.position.y - y).powi(2)
                            + (player.position.z - z).powi(2)
                            <= entry.enter_distance.powi(2)
                })
        })?
        .daily_task_id;
    record_daily_spawned_defeat(state, now_ms, task, placement.scene, placement.group, placement.config)
}

pub(crate) fn record_daily_spawned_defeat(
    state: &mut BasicFeatureState,
    now_ms: u64,
    task_id: u32,
    scene: u32,
    group: u32,
    config: u32,
) -> Option<ef::WorldOwnerDailyTaskNotify> {
    record_daily_spawned_defeat_with_info(state, now_ms, task_id, scene, group, config).map(|(notify, _)| notify)
}

pub(crate) fn record_daily_spawned_defeat_with_info(
    state: &mut BasicFeatureState,
    now_ms: u64,
    task_id: u32,
    scene: u32,
    group: u32,
    config: u32,
) -> Option<(ef::WorldOwnerDailyTaskNotify, ef::DailyTaskInfo)> {
    let board = state.daily_task_board.as_mut()?;
    let source = format!("{scene}/{group}/{config}");
    if board.day != daily_task_day(now_ms) || board.counted_monsters.contains(&source) {
        return None;
    }
    let task = board
        .tasks
        .iter_mut()
        .find(|task| task.daily_task_id == task_id && !task.is_finished)?;
    task.progress = task.progress.saturating_add(1).min(task.finish_progress);
    task.is_finished = task.progress == task.finish_progress;
    let updated_task = task.clone();
    board.counted_monsters.push(source);
    let notify = ef::WorldOwnerDailyTaskNotify {
        filter_city_id: state.daily_task_filter_city,
        finished_daily_task_num: board.tasks.iter().filter(|task| task.is_finished).count() as u32,
        task_list: board.tasks.clone(),
    };
    Some((notify, updated_task))
}

pub(crate) fn record_daily_challenge_completed(
    state: &mut BasicFeatureState,
    now_ms: u64,
    task_id: u32,
) -> Option<(ef::WorldOwnerDailyTaskNotify, ef::DailyTaskInfo)> {
    let board = state.daily_task_board.as_mut()?;
    if board.day != daily_task_day(now_ms) {
        return None;
    }
    let task = board
        .tasks
        .iter_mut()
        .find(|task| task.daily_task_id == task_id && !task.is_finished)?;
    task.progress = task.finish_progress.max(1);
    task.is_finished = true;
    let updated_task = task.clone();
    let notify = ef::WorldOwnerDailyTaskNotify {
        filter_city_id: state.daily_task_filter_city,
        finished_daily_task_num: board.tasks.iter().filter(|task| task.is_finished).count() as u32,
        task_list: board.tasks.clone(),
    };
    Some((notify, updated_task))
}

#[derive(Clone, PartialEq, Message)]
struct SavedCityReputation {
    #[prost(uint32, repeated, tag = "1")]
    levels: Vec<u32>,
    #[prost(uint32, repeated, tag = "2")]
    exploration: Vec<u32>,
    #[prost(uint32, repeated, tag = "3")]
    quests: Vec<u32>,
    #[prost(uint32, repeated, tag = "4")]
    requests: Vec<u32>,
}

impl BasicFeatureState {
    pub(crate) fn ice_gadget_snapshot(&self, scene: u32, uid: u32) -> ef::IceCreatureAllGadgetInfoNotify {
        ef::IceCreatureAllGadgetInfoNotify {
            ice_creature_gadget_info_list: self
                .placed_ice_creatures
                .values()
                .filter(|item| item.scene_id == scene)
                .cloned()
                .collect(),
            uid,
        }
    }

    pub(crate) fn clear_gcg_duel(&mut self) {
        self.gcg_duel = None;
    }

    pub(crate) fn has_settled_gcg_duel(&self) -> bool {
        self.gcg_duel.as_ref().is_some_and(|duel| duel.finished)
    }

    pub(crate) fn has_initialized_gcg_duel(&self) -> bool {
        self.gcg_duel.as_ref().is_some_and(|duel| !duel.is_loading())
    }

    pub(crate) fn unfinished_daily_tasks(&self, now_ms: u64) -> impl Iterator<Item = u32> + '_ {
        self.daily_task_board
            .iter()
            .filter(move |board| board.day == daily_task_day(now_ms))
            .flat_map(|board| &board.tasks)
            .filter(|task| !task.is_finished)
            .map(|task| task.daily_task_id)
    }

    pub(crate) fn daily_commission_state(
        &self,
        encounter: &astralia_core::domain::DailyEncounter,
        now: u64,
    ) -> Option<astralia_core::domain::DailyCommissionState> {
        let day = daily_task_day(now);
        let board = self.daily_task_board.as_ref().filter(|board| board.day == day)?;
        let task = board.tasks.iter().find(|task| task.daily_task_id == encounter.task)?;
        let mut defeated = BTreeSet::new();
        let initial_targets = match encounter.target_gadget_id {
            Some(target) => encounter.objects.iter().filter(|object| {
                matches!(object, astralia_core::domain::DailyObjectPlacement::Gadget { id, .. } if *id == target)
            }).count(),
            None => encounter.monsters.len(),
        };
        if !encounter.challenge_mode && initial_targets >= task.finish_progress as usize {
            for source in &board.counted_monsters {
                let mut parts = source.split('/');
                let mut next = || parts.next()?.parse::<u32>().ok();
                if let (Some(scene), Some(group), Some(config)) = (next(), next(), next())
                    && scene == encounter.scene
                    && encounter.group_scripts.contains_key(&group)
                {
                    defeated.insert((group, config));
                }
            }
        }
        Some(astralia_core::domain::DailyCommissionState {
            day,
            board_revision: board.revision,
            defeated,
        })
    }

    pub(crate) fn start_scene_time(&mut self, scene: u32) -> cn::scene_context::SceneTime {
        self.weather.enter_scene();
        let now = std::time::Instant::now();
        self.game_clock_resume(now);
        self.scene_elapsed = std::time::Duration::ZERO;
        self.scene_started = Some(now);
        self.is_paused = false;
        cn::scene_context::SceneTime {
            scene,
            paused: false,
            elapsed_ms: 0,
        }
    }

    pub(crate) fn current_scene_time(&self, scene: u32) -> cn::scene_context::SceneTime {
        let mut elapsed = self.scene_elapsed;
        if !self.is_paused
            && let Some(started) = self.scene_started
        {
            elapsed = elapsed.saturating_add(started.elapsed());
        }
        cn::scene_context::SceneTime {
            scene,
            paused: self.is_paused,
            elapsed_ms: elapsed.as_millis() as u64,
        }
    }

    pub(crate) fn configure_game_clock(&mut self, day_duration_ms: u64) {
        self.game_day_duration_ms = day_duration_ms;
    }

    fn game_clock_resume(&mut self, now: std::time::Instant) {
        self.game_clock_started.get_or_insert(now);
    }

    pub(crate) fn current_game_time(&self) -> u32 {
        self.game_time_at(std::time::Instant::now())
    }

    pub(crate) fn advancing_game_time(&self) -> Option<u32> {
        (self.game_day_duration_ms != 0).then(|| self.current_game_time())
    }

    fn game_time_at(&self, now: std::time::Instant) -> u32 {
        if self.game_day_duration_ms == 0 {
            return self.game_time;
        }
        let elapsed = self.game_clock_elapsed
            + self
                .game_clock_started
                .map_or(std::time::Duration::ZERO, |start| now.saturating_duration_since(start));
        let day = u128::from(self.game_day_duration_ms);
        let minutes = (elapsed.as_millis() % day * 1440 / day) as u32;
        (self.game_time + minutes) % 1440
    }

    pub(crate) fn set_game_time(&mut self, minute: u32) {
        self.game_time = minute;
        self.game_clock_elapsed = std::time::Duration::ZERO;
        self.game_clock_started = (!self.is_paused).then(std::time::Instant::now);
    }

    pub(crate) fn record_chat(
        &mut self,
        sender: u32,
        recipient: u32,
        now: u64,
        text: String,
    ) -> astralia_protocol::canonical::chat::Info {
        let sequence = self
            .chat_history
            .iter()
            .map(|entry| entry.sequence)
            .max()
            .unwrap_or_default()
            .saturating_add(1);
        self.chat_history.push(SavedChatEntry {
            sender_uid: sender,
            target_uid: recipient,
            time_sec: (now / 1000) as u32,
            sequence,
            text: text.clone(),
        });
        let excess = self.chat_history.len().saturating_sub(200);
        self.chat_history.drain(..excess);
        astralia_protocol::canonical::chat::info(sender, recipient, now, sequence, text)
    }
    pub(crate) fn saved_with_game_time(&self, minute: u32) -> SavedBasicFeatures {
        let mut saved = self.saved();
        saved.game_time = Some(minute);
        saved
    }

    fn scene_pause(&mut self, scene: u32, paused: bool, now: std::time::Instant) -> cn::scene_context::SceneTime {
        if let Some(started) = self.scene_started {
            self.scene_elapsed += now.saturating_duration_since(started);
        }
        self.scene_started = (!paused).then_some(now);
        if paused {
            if let Some(started) = self.game_clock_started.take() {
                self.game_clock_elapsed += now.saturating_duration_since(started);
            }
        } else {
            self.game_clock_resume(now);
        }
        self.is_paused = paused;
        cn::scene_context::SceneTime {
            scene,
            paused,
            elapsed_ms: u64::try_from(self.scene_elapsed.as_millis()).unwrap_or(u64::MAX),
        }
    }

    pub(crate) fn saved(&self) -> SavedBasicFeatures {
        SavedBasicFeatures {
            shop_bought: self.shop_bought.values().cloned().collect(),
            recharge_products: self.recharge_products.clone(),
            shop_material_ids: self.shop_material_ids.iter().copied().collect(),
            map_marks: self.map_marks.clone(),
            equip_locks: self.equip_locks.iter().copied().collect(),
            widget_slots: self.widget_slots.values().cloned().collect(),
            widget_quick_slots: self.widget_quick_slots.clone(),
            team_names: self.team_names.clone(),
            nickname: self.nickname_edited.then(|| self.nickname.clone()),
            signature: Some(self.signature.clone()),
            birthday: self.birthday.map(|(month, day)| bf::Birthday { month, day }),
            showcase: Some(bf::UpdatePlayerShowAvatarListRsp {
                is_show_avatar: self.is_show_avatar,
                is_show_constellation_num: self.is_show_constellation_num,
                show_avatar_id_list: self.show_avatar_ids.clone(),
                retcode: 0,
            }),
            namecards: Some(bf::UpdatePlayerShowNameCardListRsp {
                show_name_card_id_list: self.show_name_card_ids.clone(),
                retcode: 0,
            }),
            friend_remarks: self.friend_remarks.clone(),
            chat_emojis: Some(self.chat_emojis.clone()),
            background_active_widgets: self.background_active_widgets.iter().copied().collect(),
            lunch_box_slots: self.lunch_box_slots.clone(),
            chat_language: self.chat_language.code().into(),
            uid_watermark: self.uid_watermark.clone(),
            game_time: Some(self.game_time),
            world_level: Some(self.world_level),
            avatar_flycloaks: self.avatar_flycloaks.clone(),
            avatar_costumes: self.avatar_costumes.clone(),
            avatar_ornaments: self.avatar_ornaments.clone(),
            avatar_weapon_skins: self.avatar_weapon_skins.clone(),
            avatar_trace_effects: self.avatar_trace_effects.clone(),
            anchor_points: self.anchor_points.values().cloned().collect(),
            blacklist: self.blacklist.iter().copied().collect(),
            friend_enter_home_option: Some(self.friend_enter_home_option),
            avatar_extra_levels: self.avatar_extra_levels.clone(),
            avatar_promote_levels: self.avatar_promote_levels.clone(),
            avatar_levels: self.avatar_levels.clone(),
            avatar_exp: self.avatar_exp.clone(),
            saved_elemental_energy: self.saved_elemental_energy.clone(),
            starred_reliquaries: self.starred_reliquaries.iter().copied().collect(),
            focused_avatars: self.focused_avatars.iter().copied().collect(),
            claimed_fetter_rewards: self
                .claimed_fetter_rewards
                .iter()
                .map(|&(avatar_guid, fetter_level)| SavedFetterReward {
                    avatar_guid,
                    fetter_level,
                })
                .collect(),
            starred_foods: self.starred_foods.iter().copied().collect(),
            gcg_decks: self.gcg_decks.clone(),
            gcg_deck_names: self.gcg_deck_names.clone(),
            reliquary_filters: self.reliquary_filters.values().cloned().collect(),
            relic_side_filters: self.relic_side_filters.clone(),
            blossom_resin: self.blossom_resin.clone(),
            weekly_boss_claims: self.weekly_boss_claims.clone(),
            music_game_settings: self.music_game_settings.clone(),
            gcg_card_faces: self.gcg_card_faces.clone(),
            battle_pass_plan: Some(self.battle_pass_plan),
            battle_pass_level: Some(self.battle_pass_level),
            battle_pass_point: Some(self.battle_pass_point),
            battle_pass_taken_rewards: self
                .battle_pass_taken_rewards
                .iter()
                .map(|&(unlock_status, level, reward_id)| SavedBattlePassReward {
                    unlock_status,
                    level,
                    reward_id,
                })
                .collect(),
            anecdote_wished_npc: Some(self.anecdote_wished_npc),
            anecdote_claimed_rewards: self.anecdote_claimed_rewards.iter().copied().collect(),
            gacha_wishes: self
                .extended
                .gacha_wish_by_banner
                .iter()
                .map(|(&(gacha_type, schedule_id), &(item_id, progress))| SavedGachaWish {
                    gacha_type,
                    schedule_id,
                    item_id,
                    progress,
                })
                .collect(),
            chat_history: self.chat_history.iter().rev().take(200).rev().cloned().collect(),
            read_push_tips: self.read_push_tips.iter().copied().collect(),
            deleted_item_guids: self.deleted_item_guids.iter().copied().collect(),
            crafted_reliquaries: self
                .crafted_reliquaries
                .values()
                .filter(|item| !self.deleted_item_guids.contains(&item.guid))
                .cloned()
                .collect(),
            item_count_overrides: self.item_count_overrides.clone(),
            learned_forge_ids: self.learned_forge_ids.iter().copied().collect(),
            expeditions: self.expeditions.clone(),
            ice_creature_type_gadgets: self
                .ice_creature_type_gadgets
                .iter()
                .map(|(&type_id, &(gadget_id, auto_replace))| ef::IceCreatureTypeGadget {
                    auto_replace,
                    r#type: type_id,
                    gadget_id: gadget_id,
                })
                .collect(),
            open_states: self.open_states.clone(),
            saved_regional_gauges: self.saved_regional_gauges.clone(),
            placed_ice_creatures: self.placed_ice_creatures.values().cloned().collect(),
            next_ice_creature_seq: self.next_ice_creature_seq,
            ice_creature_rotations: self.ice_creature_rotations.clone(),
            player_options: Some(SavedPlayerOptions {
                widget_settings: self.widget_settings.clone(),
                music_game_mods: self.music_game_mods.clone(),
                daily_task_filter_city: self.daily_task_filter_city,
                daily_task_board: self.daily_task_board.clone(),
                daily_score_claim_day: self.daily_score_claim_day,
                mare_completed: self.mare_completed.iter().copied().collect(),
                mare_claimed: self.mare_claimed.iter().copied().collect(),
                daily_paid_tasks: self.daily_paid_tasks.clone(),
                daily_attendance: self.daily_attendance.clone(),
                seen_home_modules: self.seen_home_modules.iter().copied().collect(),
                home_blueprint_friend_options: self.home_blueprint_friend_options.clone(),
                home_blueprint_copy_opts: self.home_blueprint_copy_opts.clone(),
                deleted_blueprint_slots: self.deleted_blueprint_slots.iter().copied().collect(),
                ugc_music_allow_import: self.ugc_music_allow_import.clone(),
                activity_social_public: self
                    .activity_social_public
                    .iter()
                    .map(|(&(schedule_id, play_type), &is_on)| bf::SetActivitySocialPublicReq {
                        schedule_id,
                        play_type,
                        is_on,
                    })
                    .collect(),
                stranger_chat_setting: self.beyond_hall.stranger_chat_setting.clone(),
                city_reputation: self
                    .taken_reputation_levels
                    .keys()
                    .chain(self.taken_reputation_explores.keys())
                    .chain(self.taken_reputation_quests.keys())
                    .chain(self.accepted_reputation_requests.keys())
                    .map(|&city| {
                        let ids = |map: &BTreeMap<u32, BTreeSet<u32>>| {
                            map.get(&city).into_iter().flatten().copied().collect()
                        };
                        (
                            city,
                            SavedCityReputation {
                                levels: ids(&self.taken_reputation_levels),
                                exploration: ids(&self.taken_reputation_explores),
                                quests: ids(&self.taken_reputation_quests),
                                requests: ids(&self.accepted_reputation_requests),
                            },
                        )
                    })
                    .collect(),
                home_bgm_id: self.extended.home_bgm_id,
                fireworks_reforms: self.extended.fireworks_reforms.values().cloned().collect(),
                fireworks_scheme: self.extended.active_fireworks_scheme.clone(),
                week_active_selections: self.extended.week_active_selections.clone(),
                home_arrangements: self.extended.home_arrangements.clone(),
                beyond_costume_sets: self.beyond_costume_sets.values().cloned().collect(),
                equipped_wardrobe_styles: self.equipped_wardrobe_styles.clone(),
                trial_wardrobe_slots: self.trial_wardrobe_slots.clone(),
                wardrobe_expressions: self.wardrobe_expressions.clone(),
                wardrobe_transfer_effect: self.wardrobe_transfer_effect,
                hall_archives: self.beyond_hall.archives.clone(),
                hall_archive_covers: self.beyond_hall.archive_covers.clone(),
                hall_archives_initialized: self.beyond_hall.archives_initialized,
                owned_halls: self.beyond_hall.saved_halls(),
                next_hall_sequence: self.beyond_hall.next_hall_seq,
                hall_archives_use_swapped_fields: false,
                hall_archives_use_native_fields: true,
            }),
        }
    }

    pub(crate) fn restore(&mut self, saved: SavedBasicFeatures) {
        self.blossom_resin = saved.blossom_resin;
        self.weekly_boss_claims = saved.weekly_boss_claims;
        self.shop_bought = saved
            .shop_bought
            .into_iter()
            .map(|entry| ((entry.shop_type, entry.goods_id), entry))
            .collect();
        self.recharge_products = saved.recharge_products;
        self.shop_material_ids = saved.shop_material_ids.into_iter().collect();
        self.pending_shop_inventory.clear();
        self.map_marks = saved.map_marks.into_iter().filter(|mark| mark.quest_id == 0).collect();
        self.equip_locks = saved.equip_locks.into_iter().collect();
        self.widget_slots = saved.widget_slots.into_iter().map(|slot| (slot.tag, slot)).collect();
        self.widget_quick_slots = if saved.widget_quick_slots.is_empty() {
            vec![0; WIDGET_QUICK_SLOTS]
        } else {
            saved.widget_quick_slots
        };
        self.team_names = saved.team_names;
        self.nickname_edited = saved.nickname.is_some();
        self.nickname = saved.nickname.unwrap_or_else(|| "Player".into());
        self.signature = saved.signature.unwrap_or_else(|| "".into());
        self.birthday = saved.birthday.map(|birthday| (birthday.month, birthday.day));
        if let Some(showcase) = saved.showcase {
            self.is_show_avatar = showcase.is_show_avatar;
            self.is_show_constellation_num = showcase.is_show_constellation_num;
            self.show_avatar_ids = showcase.show_avatar_id_list;
        }
        if let Some(namecards) = saved.namecards {
            self.show_name_card_ids = namecards.show_name_card_id_list;
        }
        self.friend_remarks = saved.friend_remarks;
        self.chat_emojis = saved.chat_emojis.unwrap_or_default();
        self.background_active_widgets = saved.background_active_widgets.into_iter().collect();
        self.lunch_box_slots = saved.lunch_box_slots;
        self.chat_language = astralia_core::replies::Language::parse(&saved.chat_language).unwrap_or_default();
        self.uid_watermark = saved.uid_watermark;
        if let Some(gt) = saved.game_time {
            self.game_time = cn::scene_context::saved_game_minute(gt);
        }
        if let Some(wl) = saved.world_level.filter(|&w| w <= 9) {
            self.world_level = wl;
        }
        self.avatar_flycloaks = saved.avatar_flycloaks;
        self.avatar_costumes = saved.avatar_costumes;
        self.avatar_ornaments = saved.avatar_ornaments;
        self.avatar_weapon_skins = saved.avatar_weapon_skins;
        self.avatar_trace_effects = saved.avatar_trace_effects;
        self.anchor_points = saved
            .anchor_points
            .into_iter()
            .map(|ap| (ap.anchor_point_id, ap))
            .collect();
        self.next_anchor_point_id = self.anchor_points.keys().copied().max().unwrap_or(0).saturating_add(1);
        self.blacklist = saved.blacklist.into_iter().collect();
        if let Some(opt) = saved.friend_enter_home_option {
            self.friend_enter_home_option = opt;
        }
        self.avatar_extra_levels = saved.avatar_extra_levels;
        self.avatar_promote_levels = saved.avatar_promote_levels;
        self.avatar_levels = saved.avatar_levels;
        self.avatar_exp = saved.avatar_exp;
        self.saved_elemental_energy = saved.saved_elemental_energy;
        self.starred_reliquaries = saved.starred_reliquaries.into_iter().collect();
        self.focused_avatars = saved.focused_avatars.into_iter().collect();
        self.claimed_fetter_rewards = saved
            .claimed_fetter_rewards
            .into_iter()
            .map(|r| (r.avatar_guid, r.fetter_level))
            .collect();
        self.starred_foods = saved.starred_foods.into_iter().collect();
        self.gcg_decks = saved.gcg_decks;
        self.gcg_deck_names = saved.gcg_deck_names;
        self.reliquary_filters = saved
            .reliquary_filters
            .into_iter()
            .map(|filter| ((filter.avatar_id, filter.avatar_element_type, filter.index), filter))
            .collect();
        self.relic_side_filters = saved.relic_side_filters;
        self.music_game_settings = saved.music_game_settings;
        self.gcg_card_faces = saved.gcg_card_faces;
        if let Some(plan) = saved.battle_pass_plan.filter(|&p| (1..=4).contains(&p)) {
            self.battle_pass_plan = plan;
        } else if let Some(raw) = saved.battle_pass_plan.filter(|&p| p > 4) {
            self.battle_pass_plan = cn::profile_resources::loaded()
                .and_then(|r| r.battle_pass.as_ref().cloned())
                .and_then(|bp| {
                    bp.plan_details
                        .iter()
                        .find(|d| d.option_id == raw || d.plan_id == raw)
                        .map(|d| d.plan_id)
                })
                .filter(|&p| (1..=4).contains(&p))
                .unwrap_or(1);
        }
        if let Some(lv) = saved.battle_pass_level.filter(|&l| l > 0) {
            self.battle_pass_level = lv.min(50);
        }
        if let Some(pt) = saved.battle_pass_point {
            self.battle_pass_point = pt;
        }
        self.battle_pass_taken_rewards = saved
            .battle_pass_taken_rewards
            .into_iter()
            .filter(|r| {
                (r.unlock_status == 1 || r.unlock_status == 2) && (1..=50).contains(&r.level) && r.reward_id > 0
            })
            .map(|r| (r.unlock_status, r.level, r.reward_id))
            .collect();
        if let Some(npc) = saved.anecdote_wished_npc {
            self.anecdote_wished_npc = npc;
        }
        self.anecdote_claimed_rewards = saved.anecdote_claimed_rewards.into_iter().collect();
        self.extended.gacha_wish_target.clear();
        self.extended.gacha_wish_by_banner = saved
            .gacha_wishes
            .into_iter()
            .filter(|w| astralia_protocol::canonical::gacha::valid_wish(w.gacha_type, w.schedule_id, w.item_id))
            .map(|w| ((w.gacha_type, w.schedule_id), (w.item_id, w.progress)))
            .collect();
        for (&(_, sched), &(item_id, _)) in &self.extended.gacha_wish_by_banner {
            self.extended.gacha_wish_target.insert(sched, item_id);
        }
        self.chat_history = saved.chat_history;
        self.read_push_tips = saved.read_push_tips.into_iter().collect();
        self.deleted_item_guids = saved.deleted_item_guids.into_iter().collect();
        self.crafted_reliquaries = saved
            .crafted_reliquaries
            .into_iter()
            .filter(|item| !self.deleted_item_guids.contains(&item.guid))
            .map(|item| (item.guid, item))
            .collect();
        self.item_count_overrides = saved.item_count_overrides;
        self.learned_forge_ids = saved.learned_forge_ids.into_iter().collect();
        self.expeditions = saved.expeditions;
        self.ice_creature_type_gadgets = saved
            .ice_creature_type_gadgets
            .into_iter()
            .filter(|g| g.gadget_id != 0 && g.r#type != 0)
            .map(|g| {
                let (type_id, gadget_id) = if g.gadget_id >= 100_000 && g.r#type < 100_000 {
                    (g.r#type, g.gadget_id)
                } else {
                    (g.gadget_id, g.r#type)
                };
                (type_id, (gadget_id, g.auto_replace))
            })
            .collect();
        self.open_states = saved.open_states;
        self.saved_regional_gauges = saved.saved_regional_gauges;
        self.placed_ice_creatures = saved
            .placed_ice_creatures
            .into_iter()
            .filter(|creature| creature.entity_id != 0 && creature.guid != 0)
            .map(|creature| (creature.entity_id, creature))
            .collect();
        self.next_ice_creature_seq = saved.next_ice_creature_seq.max(1);
        self.ice_creature_rotations = saved.ice_creature_rotations;
        let options = saved.player_options.unwrap_or_default();
        self.widget_settings = options.widget_settings;
        self.music_game_mods = options.music_game_mods;
        self.daily_task_filter_city = options.daily_task_filter_city;
        self.daily_task_board = options.daily_task_board;
        self.daily_score_claim_day = options.daily_score_claim_day;
        self.mare_completed = options.mare_completed.into_iter().collect();
        self.mare_claimed = options.mare_claimed.into_iter().collect();
        self.daily_paid_tasks = options.daily_paid_tasks;
        self.daily_attendance = options.daily_attendance;
        self.seen_home_modules = options.seen_home_modules.into_iter().collect();
        self.home_blueprint_friend_options = options.home_blueprint_friend_options;
        self.home_blueprint_copy_opts = options.home_blueprint_copy_opts;
        self.deleted_blueprint_slots = options.deleted_blueprint_slots.into_iter().collect();
        self.ugc_music_allow_import = options.ugc_music_allow_import;
        self.activity_social_public = options
            .activity_social_public
            .into_iter()
            .map(|req| ((req.schedule_id, req.play_type), req.is_on))
            .collect();
        self.beyond_hall.stranger_chat_setting = options.stranger_chat_setting;
        self.taken_reputation_levels.clear();
        self.taken_reputation_explores.clear();
        self.taken_reputation_quests.clear();
        self.accepted_reputation_requests.clear();
        for (city, data) in options.city_reputation {
            if !data.levels.is_empty() {
                self.taken_reputation_levels
                    .insert(city, data.levels.into_iter().collect());
            }
            if !data.exploration.is_empty() {
                self.taken_reputation_explores
                    .insert(city, data.exploration.into_iter().collect());
            }
            if !data.quests.is_empty() {
                self.taken_reputation_quests
                    .insert(city, data.quests.into_iter().collect());
            }
            if !data.requests.is_empty() {
                self.accepted_reputation_requests
                    .insert(city, data.requests.into_iter().collect());
            }
        }
        self.extended.home_bgm_id = options.home_bgm_id;
        self.extended.homeworld_bgm_id = options.home_bgm_id;
        self.extended.fireworks_reforms = options
            .fireworks_reforms
            .into_iter()
            .map(|reform| (reform.id, reform))
            .collect();
        self.extended.active_fireworks_scheme = options.fireworks_scheme;
        self.extended.week_active_selections = options.week_active_selections;
        self.extended.home_arrangements = options.home_arrangements;
        let resources = cn::profile_resources::loaded();
        let doll = resources.as_ref().and_then(|r| r.beyond_doll.as_ref());
        self.beyond_costume_sets = options
            .beyond_costume_sets
            .into_iter()
            .filter(|set| set.native_parts)
            .filter_map(|mut set| {
                let detail = set.detail.as_mut()?;
                set.index = detail.style_index;
                if let Some(doll) = doll {
                    doll.normalize_wardrobe_outfit(detail).ok()?;
                }
                Some(((set.avatar_guid, set.index), set))
            })
            .collect();
        self.equipped_wardrobe_styles = options
            .equipped_wardrobe_styles
            .into_iter()
            .filter(|(guid, index)| {
                self.beyond_costume_sets
                    .get(&(*guid, *index))
                    .is_some_and(|set| set.native_parts)
            })
            .collect();
        self.trial_wardrobe_slots = options
            .trial_wardrobe_slots
            .into_iter()
            .filter(|(guid, index)| {
                self.beyond_costume_sets
                    .get(&(*guid, *index))
                    .is_some_and(|set| set.native_parts)
            })
            .collect();
        self.wardrobe_expressions = options.wardrobe_expressions;
        self.wardrobe_transfer_effect = options.wardrobe_transfer_effect;
        self.beyond_hall.archives = options.hall_archives;
        if !options.hall_archives_use_native_fields {
            for (&slot, archive) in &mut self.beyond_hall.archives {
                if let Some(info) = &mut archive.basic_info {
                    if options.hall_archives_use_swapped_fields {
                        info.hall_config_id = info.revision;
                    }
                    info.archive_index = slot;
                    info.revision = archive.version;
                }
            }
        }
        self.beyond_hall.archive_covers = options.hall_archive_covers;
        self.beyond_hall.archives_initialized = options.hall_archives_initialized;
        self.beyond_hall
            .restore_halls(options.owned_halls, options.next_hall_sequence);
    }

    pub(crate) fn beyond_costume_sets(&self, guid: u64) -> Vec<cn::BeyondCostumeSetInfo> {
        self.beyond_costume_sets
            .range((guid, u32::MIN)..=(guid, u32::MAX))
            .filter_map(|(_, set)| set.native_parts.then(|| set.detail.clone()).flatten())
            .collect()
    }

    fn wardrobe_sets(&self, avatar: &cn::AvatarProbe, active_slot: u32) -> Vec<cn::BeyondCostumeSetInfo> {
        let mut sets = BTreeMap::new();
        sets.extend(avatar.avatar_costume_set.clone().map(|set| (set.style_index, set)));
        sets.extend(
            self.beyond_costume_sets(avatar.guid)
                .into_iter()
                .map(|set| (set.style_index, set)),
        );
        if active_slot != 0
            && let Some(equipped) = self
                .equipped_wardrobe(avatar.guid)
                .or_else(|| sets.get(&active_slot).cloned())
                .or_else(|| avatar.avatar_costume_set.clone())
        {
            sets.insert(
                active_slot,
                cn::BeyondCostumeSetInfo {
                    style_index: active_slot,
                    ..equipped
                },
            );
        }
        sets.into_values().collect()
    }

    fn selected_wardrobe_slot(&self, guid: u64) -> Option<u32> {
        self.trial_wardrobe_slots
            .get(&guid)
            .or_else(|| self.equipped_wardrobe_styles.get(&guid))
            .copied()
    }

    pub(crate) fn equipped_wardrobe(&self, guid: u64) -> Option<cn::BeyondCostumeSetInfo> {
        let index = self.selected_wardrobe_slot(guid)?;
        let set = self.beyond_costume_sets.get(&(guid, index))?;
        set.native_parts.then(|| set.detail.clone()).flatten()
    }

    pub(crate) fn ornaments_for(&self, avatar: u32) -> Vec<u32> {
        let Some(resources) = cn::profile_resources::loaded() else {
            return Vec::new();
        };
        let Some(cosmetics) = &resources.cosmetics_extra else {
            return Vec::new();
        };
        let mut selected = BTreeMap::new();
        for (&group, &id) in cosmetics.ornament_defaults.iter().chain(&self.avatar_ornaments) {
            if cosmetics.ornament_slots.get(&id) == Some(&(avatar, group)) {
                selected.insert(group, id);
            }
        }
        selected.into_values().collect()
    }

    pub(crate) fn acknowledge_ornaments(&self, mut ids: Vec<u32>) -> Vec<u32> {
        let Some(resources) = cn::profile_resources::loaded() else {
            return Vec::new();
        };
        let Some(catalog) = &resources.cosmetics_extra else {
            return Vec::new();
        };
        ids.retain(|id| catalog.ornament_slots.contains_key(id));
        ids
    }

    pub(crate) fn select_ornaments(&mut self, ids: &[u32], snapshot: bool) -> Option<u32> {
        let resources = cn::profile_resources::loaded()?;
        let slots = &resources.cosmetics_extra.as_ref()?.ornament_slots;
        let mut ids = ids.iter().copied().filter(|&id| id != 0).peekable();
        let avatar = if let Some(id) = ids.peek() {
            slots.get(id)?.0
        } else {
            let mut owners = self
                .avatar_ornaments
                .values()
                .filter_map(|id| slots.get(id).map(|s| s.0));
            let first = owners.next()?;
            if owners.any(|owner| owner != first) || (!snapshot && self.avatar_ornaments.len() != 1) {
                return None;
            }
            first
        };
        let mut changes = BTreeMap::new();
        for id in ids {
            let &(owner, group) = slots.get(&id)?;
            if owner != avatar || changes.insert(group, id).is_some() {
                return None;
            }
        }
        if snapshot || changes.is_empty() {
            self.avatar_ornaments
                .retain(|_, id| slots.get(id).is_none_or(|s| s.0 != avatar));
        }
        let defaults = &resources.cosmetics_extra.as_ref()?.ornament_defaults;
        for (group, id) in changes {
            if defaults.get(&group) == Some(&id) {
                self.avatar_ornaments.remove(&group);
            } else {
                self.avatar_ornaments.insert(group, id);
            }
        }
        let selected = self.ornaments_for(avatar);
        for info in self.avatars.values_mut().filter(|a| a.avatar_id == avatar) {
            info.ornament_ids.clone_from(&selected);
        }
        Some(avatar)
    }

    pub(crate) fn apply_wardrobe_to_scene_member(&self, member: &mut cn::SceneTeamAvatarProbe) {
        let guid = member.avatar_guid;
        let costume = self.avatar_costumes.get(&guid).copied().unwrap_or_default();
        let trace = self.avatar_trace_effects.get(&guid).copied().unwrap_or_default();
        let skin = self.avatar_weapon_skins.get(&guid).copied().unwrap_or_default();
        let cloak = self.avatar_flycloaks.get(&guid).copied();
        let default = self
            .avatars
            .values()
            .find(|avatar| avatar.guid == guid)
            .and_then(|avatar| avatar.avatar_costume_set.as_ref());
        let equipped = self.equipped_wardrobe(guid).or_else(|| default.cloned());
        if let Some(info) = &mut member.avatar_info {
            info.costume_id = costume;
            info.ornament_ids = self.ornaments_for(info.avatar_id);
            info.trace_effect_id = trace;
            info.weapon_skin_id = skin;
            if let Some(id) = cloak {
                info.flycloak = id;
            }
            if let Some(outfit) = &equipped {
                info.avatar_costume_set = Some(outfit.clone());
            }
        }
        for avatar in member
            .scene_avatar
            .iter_mut()
            .chain(member.entity.iter_mut().filter_map(|entity| entity.avatar.as_mut()))
        {
            avatar.costume_id = costume;
            avatar.ornament_ids = self.ornaments_for(avatar.avatar_id);
            avatar.trace_effect_id = trace;
            avatar.weapon_skin_id = skin;
            if let Some(weapon) = &mut avatar.weapon {
                weapon.weapon_skin_id = skin;
            }
            if let Some(id) = cloak {
                avatar.flycloak = id;
            }
            if let Some(outfit) = &equipped {
                avatar.avatar_costume_set = Some(outfit.clone());
            }
            avatar.costume_set_list.clear();
        }
    }

    fn wardrobe_outfit_at(
        &self,
        guid: u64,
        index: u32,
        default: &cn::BeyondCostumeSetInfo,
    ) -> Option<cn::BeyondCostumeSetInfo> {
        self.beyond_costume_sets
            .get(&(guid, index))
            .filter(|set| set.native_parts)
            .and_then(|set| set.detail.clone())
            .or_else(|| (index == default.style_index).then(|| default.clone()))
    }

    fn wardrobe_equip_notify(
        &self,
        avatar_guid: u64,
        default_index: u32,
        outfit: cn::BeyondCostumeSetInfo,
    ) -> OutboundPacket {
        let normal = self
            .equipped_wardrobe_styles
            .get(&avatar_guid)
            .copied()
            .unwrap_or(default_index);
        OutboundPacket::encode(
            ef::BYD_COSTUME_NOTIFY,
            &ef::BydCostumeNotify {
                avatar_guid,
                costume_id: normal,
                byd_costume_id: self.selected_wardrobe_slot(avatar_guid).unwrap_or(default_index),
                beyond_costume_set_info: Some(outfit),
            },
        )
    }

    fn wardrobe_refresh(&self, avatar: &cn::AvatarProbe) -> OutboundPacket {
        let active_slot = cn::profile_resources::loaded()
            .and_then(|resources| resources.beyond_doll.as_ref().map(|doll| doll.active_wardrobe_slot))
            .unwrap_or_default();
        self.wardrobe_refresh_for_slot(avatar, active_slot)
    }

    fn wardrobe_refresh_for_slot(&self, avatar: &cn::AvatarProbe, active_slot: u32) -> OutboundPacket {
        OutboundPacket::encode(
            ef::BEYOND_COSTUME_SET_NOTIFY,
            &ef::BeyondCostumeSetNotify {
                avatar_guid: avatar.guid,
                costume_set_list: self.wardrobe_sets(avatar, active_slot),
            },
        )
    }

    fn save_wardrobe(
        &mut self,
        req: &ef::BeyondCostumeSetSaveReq,
        doll: &cn::profile_resources::BeyondDollResources,
        packets: &mut Vec<OutboundPacket>,
    ) -> Option<u32> {
        let operations = doll.wardrobe_operations.as_ref()?;
        let operation = req.operation.checked_shr(operations.operation_shift)?;
        let guid = req.avatar_guid;
        let avatar = self
            .avatars
            .values()
            .find(|avatar| avatar.guid == guid && doll.is_doll_avatar(avatar.avatar_id))?;
        let default = avatar.avatar_costume_set.as_ref()?;
        let normal_slot = self
            .equipped_wardrobe_styles
            .get(&guid)
            .copied()
            .unwrap_or(default.style_index);
        let mut index = req
            .costume_set_detail
            .as_ref()
            .map_or(req.target_costume_set_index, |set| set.style_index);
        let equip_trial = operation == operations.change_to_trial;
        let return_to_normal = operation == operations.change_to_normal;
        let equip_normal = return_to_normal || operation == operations.change;
        let save_regular = [
            operations.save,
            operations.add,
            operations.import,
            operations.save_trial,
        ]
        .contains(&operation);
        if operation == operations.pre_import {
            return req.costume_set_detail.as_ref().map(|_| index);
        }
        if equip_trial {
            index = doll.active_wardrobe_slot;
            if index == 0 {
                return None;
            }
        } else if return_to_normal {
            index = normal_slot;
        } else if (!equip_normal && !save_regular) || index == doll.active_wardrobe_slot {
            return None;
        }

        let key = (guid, index);
        let prior = self.beyond_costume_sets.get(&key);
        let mut outfit = match req.costume_set_detail.clone() {
            _ if return_to_normal => self.wardrobe_outfit_at(guid, index, default)?,
            Some(mut outfit) => {
                if operation == operations.save
                    && let Some(previous) = self.wardrobe_outfit_at(guid, index, default)
                {
                    outfit.costume_set = outfit.costume_set.or(previous.costume_set);
                    outfit.makeup_set = outfit.makeup_set.or(previous.makeup_set);
                }
                outfit
            }
            None if equip_normal => self.wardrobe_outfit_at(guid, index, default)?,
            None => return None,
        };
        outfit.style_index = index;
        if outfit.costume_set.is_none() && outfit.makeup_set.is_none() {
            return None;
        }
        if let Err(_costume_id) = doll.normalize_wardrobe_outfit(&mut outfit) {
            return None;
        }
        let set = SavedBeyondCostumeSet {
            avatar_guid: guid,
            index,
            name: prior.map(|set| set.name.clone()).unwrap_or_default(),
            detail: Some(outfit),
            native_parts: true,
        };
        let collection_bytes: usize = self
            .beyond_costume_sets
            .iter()
            .filter(|(stored_key, _)| **stored_key != key)
            .map(|(_, set)| set.encoded_len())
            .sum();
        if collection_bytes.saturating_add(set.encoded_len()) > 16 * 1024 {
            return None;
        }
        self.beyond_costume_sets.insert(key, set);
        if equip_trial {
            self.trial_wardrobe_slots.insert(guid, index);
        } else if equip_normal || operation == operations.save {
            self.trial_wardrobe_slots.remove(&guid);
        }
        if equip_normal || operation == operations.save || (save_regular && index == normal_slot) {
            self.equipped_wardrobe_styles.insert(guid, index);
        }

        packets.push(self.wardrobe_refresh_for_slot(avatar, doll.active_wardrobe_slot));
        let rendered_slot = self.selected_wardrobe_slot(guid).unwrap_or(normal_slot);
        if equip_trial || equip_normal || operation == operations.save || index == rendered_slot {
            let outfit = self.equipped_wardrobe(guid).unwrap_or_else(|| default.clone());
            packets.push(self.wardrobe_equip_notify(guid, default.style_index, outfit));
        }
        Some(if equip_trial {
            req.target_costume_set_index
        } else {
            index
        })
    }

    pub(crate) fn beyond_saved_outfits(
        &self,
        doll: &cn::profile_resources::BeyondDollResources,
    ) -> ef::BydCostumeLocalSetInfoInitializedNotify {
        ef::BydCostumeLocalSetInfoInitializedNotify {
            costume_beyond_expression_info_list: self
                .avatars
                .values()
                .filter(|avatar| doll.is_doll_avatar(avatar.avatar_id))
                .map(|avatar| ef::CostumeBeyondExpressionInfo {
                    avatar_guid: avatar.guid,
                    beyond_costume_set_info_list: self.wardrobe_sets(avatar, doll.active_wardrobe_slot),
                    costume_id: self
                        .equipped_wardrobe_styles
                        .get(&avatar.guid)
                        .copied()
                        .or_else(|| avatar.avatar_costume_set.as_ref().map(|set| set.style_index))
                        .unwrap_or_default(),
                    byd_costume_id: self
                        .selected_wardrobe_slot(avatar.guid)
                        .or_else(|| avatar.avatar_costume_set.as_ref().map(|set| set.style_index))
                        .unwrap_or_default(),
                    beyond_expression_info_list: self.wardrobe_expression_list(avatar.guid),
                })
                .collect(),
        }
    }

    pub(crate) fn wardrobe_snapshot(
        &self,
        traveler_id: u32,
    ) -> Option<(
        ef::BydCostumeInfoInitializedNotify,
        ef::BydCostumeLocalSetInfoInitializedNotify,
        Option<ef::BeyondShowAvatarChangeNotify>,
    )> {
        let resources = cn::profile_resources::loaded()?;
        let doll = resources.beyond_doll.as_ref()?;
        let mut owned = doll.wardrobe_snapshot()?;
        if doll.transfer_effects.contains_key(&self.wardrobe_transfer_effect) {
            owned.byd_entry_id = self.wardrobe_transfer_effect;
        }
        let selected = doll
            .doll_ids_by_traveler
            .get(&traveler_id)
            .and_then(|ids| {
                ids.iter()
                    .filter_map(|id| self.avatars.get(id))
                    .find(|avatar| avatar.avatar_costume_set.is_some())
            })
            .map(|avatar| ef::BeyondShowAvatarChangeNotify {
                costume_guid: avatar.guid,
            });

        Some((owned, self.beyond_saved_outfits(doll), selected))
    }

    fn wardrobe_expression_list(&self, guid: u64) -> Vec<ef::BeyondExpressionInfo> {
        self.wardrobe_expressions
            .get(&guid)
            .map(|update| update.beyond_expression_info_list.clone())
            .unwrap_or_default()
    }

    fn owns_wardrobe_avatar(&self, guid: u64) -> bool {
        guid != 0
            && self
                .avatars
                .values()
                .any(|avatar| avatar.guid == guid && avatar.avatar_costume_set.is_some())
    }

    pub(crate) fn widget_snapshot(&self, graeae_item: Option<u32>) -> bf::AllWidgetDataNotify {
        let mut bg: BTreeSet<u32> = self.background_active_widgets.clone();
        if let Some(item_id) = graeae_item {
            bg.insert(item_id);
        }
        let lunch_box_data = if self.lunch_box_slots.is_empty() {
            None
        } else {
            Some(bf::LunchBoxData {
                slot_material_map: self.lunch_box_slots.iter().map(|(&k, &v)| (k, v)).collect(),
            })
        };
        let mut quick_slots = self.widget_quick_slots.clone();
        if quick_slots.len() < WIDGET_QUICK_SLOTS {
            quick_slots.resize(WIDGET_QUICK_SLOTS, 0);
        }
        bf::AllWidgetDataNotify {
            background_active_widget_list: bg.into_iter().collect(),
            anchor_point_list: self.anchor_points.values().cloned().collect(),
            lunch_box_data,
            slot_list: self.widget_slots.values().cloned().collect(),
            widget_setting_list: self
                .widget_settings
                .iter()
                .map(|(&key, &value)| bf::Uint32Pair { key, value })
                .collect(),
            current_slot_num: WIDGET_QUICK_SLOTS as u32,
            material_id_list: quick_slots,
        }
    }

    pub(crate) fn widget_gadget_all_data(&self) -> bf::WidgetGadgetAllDataNotify {
        let mut by_gadget: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for (&entity_id, &(_material_id, gadget_id)) in &self.placed_widget_gadgets {
            by_gadget.entry(gadget_id).or_default().push(entity_id);
        }
        bf::WidgetGadgetAllDataNotify {
            widget_gadget_data: by_gadget
                .into_iter()
                .map(|(gadget_id, gadget_entity_id_list)| bf::WidgetGadgetData {
                    gadget_id,
                    gadget_entity_id_list,
                })
                .collect(),
        }
    }

    pub(crate) fn is_equip_locked(&self, guid: u64) -> bool {
        self.equip_locks.contains(&guid)
    }

    pub(crate) fn is_relic_starred(&self, guid: u64) -> bool {
        self.starred_reliquaries.contains(&guid)
    }

    pub(crate) fn is_avatar_focused(&self, guid: u64) -> bool {
        self.focused_avatars.contains(&guid)
    }
}

pub(crate) fn persists(cmd: u16) -> bool {
    (!matches!(
        cmd,
        ef::GET_UGC_RECORD_BRIEF_INFO_REQ
            | bf::GET_CITY_REPUTATION_INFO_REQ
            | bf::ANECDOTE_GET_DATA_REQ
            | bf::GET_SCENE_NPC_POSITION_REQ
    ) && required_feature_response(cmd).is_some())
        || matches!(
            cmd,
            bf::TAKE_DAILY_TASK_SCORE_REWARD_REQ
                | ef::DAILY_ATTENDANCE_TAKE_REWARD_REQ
                | bf::MARK_MAP_REQ
                | bf::CHANGE_TEAM_NAME_REQ
                | bf::DEL_BACKUP_AVATAR_TEAM_REQ
                | bf::SET_EQUIP_LOCK_STATE_REQ
                | bf::SET_EQUIP_LOCK_STATE_BATCH_REQ
                | bf::SET_RELIQUARY_STAR_STATE_REQ
                | bf::FOCUS_AVATAR_REQ
                | bf::AVATAR_FETTER_LEVEL_REWARD_REQ
                | bf::SET_FOOD_STAR_STATE_REQ
                | bf::GCGDS_CHANGE_DECK_NAME_REQ
                | bf::GCGDS_CHANGE_CARD_FACE_REQ
                | ef::GCGDS_CHANGE_CARD_BACK_REQ
                | ef::GCGDS_CHANGE_FIELD_REQ
                | ef::GCGDS_DECK_SAVE_REQ
                | ef::SAVE_RELIQUARY_WEAR_CUSTOM_DATA_REQ
                | ef::DELETE_RELIQUARY_WEAR_CUSTOM_DATA_REQ
                | ef::DELETE_RELIQUARY_WEAR_CUSTOM_DATA_ALT_REQ
                | ef::RELIC_SIDE_FILTER_REQ
                | ef::MUSIC_GAME_BOOK_SAVE_SETTINGS_REQ
                | bf::SET_WIDGET_SLOT_REQ
                | bf::SET_WIDGET_QUICK_SLOT_LIST_REQ
                | bf::CHANGE_WIDGET_BACKGROUND_ACTIVE_STATE_REQ
                | bf::SET_UP_LUNCH_BOX_WIDGET_REQ
                | bf::SET_PLAYER_NAME_REQ
                | bf::SET_PLAYER_SIGNATURE_REQ
                | bf::SET_PLAYER_BIRTHDAY_REQ
                | bf::UPDATE_PLAYER_SHOW_AVATAR_LIST_REQ
                | bf::UPDATE_PLAYER_SHOW_NAMECARD_LIST_REQ
                | bf::SET_FRIEND_REMARK_NAME_REQ
                | bf::SET_CHAT_EMOJI_COLLECTION_REQ
                | bf::CHANGE_GAME_TIME_REQ
                | bf::ADJUST_WORLD_LEVEL_REQ
                | bf::BUY_RESIN_REQ
                | bf::AVATAR_WEAR_FLYCLOAK_REQ
                | bf::AVATAR_CHANGE_COSTUME_REQ
                | bf::AVATAR_CHANGE_WEAPON_SKIN_REQ
                | bf::AVATAR_CHANGE_TRACE_EFFECT_REQ
                | bf::ANCHOR_POINT_OP_REQ
                | bf::QUICK_USE_WIDGET_REQ
                | bf::USE_WIDGET_CREATE_GADGET_REQ
                | bf::WIDGET_DO_BAG_REQ
                | bf::ADD_BLACKLIST_REQ
                | bf::REMOVE_BLACKLIST_REQ
                | bf::SET_FRIEND_ENTER_HOME_OPTION_REQ
                | ef::HOME_UPDATE_ARRANGEMENT_INFO_REQ
                | ef::WEEK_ACTIVE_SELECT_AVATAR_REQ
                | ef::BEYOND_COSTUME_SET_SAVE_REQ
                | ef::BEYOND_SCENE_AVATAR_COSMETIC_UPDATE_NOTIFY
                | ef::BYD_COSTUME_TRANSFER_EFFECT_INFO_UPDATE_REQ
                | ef::BYD_COSTUME_LOCAL_SET_INFO_I_UPDATE_REQ
                | ef::BEYOND_RENAME_COSTUME_SET_REQ
                | ef::BEYOND_DEL_COSTUME_SET_REQ
                | cn::beyond_hall::BEYOND_CREATE_HALL_REQ
                | cn::beyond_hall::BEYOND_HALL_CHANGE_AUTH_MODE_REQ
                | cn::beyond_hall::BEYOND_HALL_CHANGE_TAGS_REQ
                | cn::beyond_hall::BEYOND_HALL_CHANGE_DESC_REQ
                | cn::beyond_hall::HALL_PLAYER_ADMIN_REQ
                | cn::beyond_hall::HALL_SAVE_ARCHIVE_REQ
                | cn::beyond_hall::HALL_MGT_CLEAR_REQ
                | cn::beyond_hall::HALL_MGT_CREATE_REQ
                | cn::beyond_hall::BEYOND_BGM_ID_REQ
                | cn::beyond_hall::BEYOND_HALL_CHANGE_BGM_REQ
                | bf::AVATAR_EXTRA_LEVEL_UPGRADE_REQ
                | bf::AVATAR_PROMOTE_REQ
                | bf::AVATAR_UPGRADE_REQ
                | bf::BUY_GOODS_REQ
                | bf::BATCH_BUY_GOODS_REQ
                | bf::TAKE_BATTLE_PASS_REWARD_REQ
                | bf::BATTLE_PASS_SET_REWARD_PLAN_REQ
                | bf::BUY_LEVEL_REQ
                | bf::BUY_BATTLE_PASS_LEVEL_REQ
                | bf::UNLOCK_PERSONAL_LINE_REQ
                | bf::PUSH_TIPS_READ_FINISH_REQ
                | bf::SET_OPEN_STATE_REQ
                | bf::SET_CODEX_PUSHTIPS_READ_REQ
                | bf::GET_RELIQUARY_TRANSFER_REQ
                | bf::DESTROY_MATERIAL_REQ
                | bf::AVATAR_EXPEDITION_START_REQ
                | bf::AVATAR_EXPEDITION_CALL_BACK_REQ
                | bf::WIDGET_QUICK_HIT_TREE_REQ
                | ef::ICE_CREATURE_SET_TYPE_GADGET_REQ
                | ef::MCOIN_EXCHANGE_HCOIN_REQ
                | ef::RECHARGE_REQ
                | ef::GACHA_WISH_REQ
        )
}

pub(crate) fn required_feature_response(cmd: u16) -> Option<u16> {
    Some(match cmd {
        bf::BUY_RESIN_REQ => bf::BUY_RESIN_RSP,
        ef::TAKE_WORLD_WATCHER_REWARD_REQ => ef::TAKE_WORLD_WATCHER_REWARD_RSP,
        bf::TAKE_DAILY_TASK_SCORE_REWARD_REQ => bf::TAKE_DAILY_TASK_SCORE_REWARD_RSP,
        ef::DAILY_ATTENDANCE_TAKE_REWARD_REQ => ef::DAILY_ATTENDANCE_TAKE_REWARD_RSP,
        bf::COMBINE_REQ => bf::COMBINE_RSP,
        cn::beyond_hall::BEYOND_ENTER_RANDOM_PUBLIC_HALL_REQ => {
            cn::beyond_hall::BEYOND_ENTER_RANDOM_PUBLIC_HALL_RSP
        }
        cn::beyond_hall::BEYOND_ENTERING_DATA_REQ => cn::beyond_hall::BEYOND_ENTERING_DATA_RSP,
        bf::SET_WIDGET_SETTING_REQ => bf::SET_WIDGET_SETTING_RSP,
        bf::MUSIC_GAME_BOOK_SAVE_MODS_REQ => bf::MUSIC_GAME_BOOK_SAVE_MODS_RSP,
        bf::DAILY_TASK_FILTER_CITY_REQ => bf::DAILY_TASK_FILTER_CITY_RSP,
        bf::HOME_MODULE_SEEN_REQ => bf::HOME_MODULE_SEEN_RSP,
        bf::HOME_SET_BLUEPRINT_FRIEND_OPTION_REQ => bf::HOME_SET_BLUEPRINT_FRIEND_OPTION_RSP,
        bf::HOME_SET_BLUEPRINT_SLOT_OPTION_REQ => bf::HOME_SET_BLUEPRINT_SLOT_OPTION_RSP,
        bf::HOME_DELETE_BLUEPRINT_REQ => bf::HOME_DELETE_BLUEPRINT_RSP,
        bf::SET_UGC_MUSIC_OPTION_REQ => bf::SET_UGC_MUSIC_OPTION_RSP,
        ef::GET_UGC_RECORD_BRIEF_INFO_REQ => ef::GET_UGC_RECORD_BRIEF_INFO_RSP,
        bf::SET_ACTIVITY_SOCIAL_PUBLIC_REQ => bf::SET_ACTIVITY_SOCIAL_PUBLIC_RSP,
        bf::PLAYER_SET_STRANGER_CHAT_SETTING_REQ => bf::PLAYER_SET_STRANGER_CHAT_SETTING_RSP,
        bf::TAKE_CITY_REPUTATION_LEVEL_REWARD_REQ => bf::TAKE_CITY_REPUTATION_LEVEL_REWARD_RSP,
        bf::TAKE_CITY_REPUTATION_EXPLORE_REWARD_REQ => bf::TAKE_CITY_REPUTATION_EXPLORE_REWARD_RSP,
        bf::TAKE_CITY_REPUTATION_PARENT_QUEST_REQ => bf::TAKE_CITY_REPUTATION_PARENT_QUEST_RSP,
        bf::ACCEPT_CITY_REPUTATION_REQUEST_REQ => bf::ACCEPT_CITY_REPUTATION_REQUEST_RSP,
        bf::CANCEL_CITY_REPUTATION_REQUEST_REQ => bf::CANCEL_CITY_REPUTATION_REQUEST_RSP,
        bf::GET_CITY_REPUTATION_INFO_REQ => bf::GET_CITY_REPUTATION_INFO_RSP,
        bf::ANECDOTE_GET_DATA_REQ => bf::ANECDOTE_GET_DATA_RSP,
        bf::GET_SCENE_NPC_POSITION_REQ => bf::GET_SCENE_NPC_POSITION_RSP,
        ef::HOME_CHANGE_BGM_REQ => ef::HOME_CHANGE_BGM_NOTIFY,
        ef::HOMEWORLD_CHANGE_REQ => ef::HOMEWORLD_CHANGE_RSP,
        ef::LAUNCH_FIREWORKS_REQ => ef::FIREWORKS_LAUNCH_DATA_NOTIFY,
        ef::REFORM_FIREWORKS_REQ => ef::FIREWORKS_REFORM_DATA_NOTIFY,
        bf::GADGET_INTERACT_REQ => bf::GADGET_INTERACT_RSP,
        bf::EXECUTE_GADGET_LUA_REQ => bf::EXECUTE_GADGET_LUA_RSP,
        bf::RELIQUARY_DECOMPOSE_REQ => bf::RELIQUARY_DECOMPOSE_RSP,
        bf::AVATAR_EXPEDITION_GET_REWARD_REQ => bf::AVATAR_EXPEDITION_GET_REWARD_RSP,
        bf::FORGE_START_REQ => bf::FORGE_START_RSP,
        bf::USE_ITEM_REQ => bf::USE_ITEM_RSP,
        _ => return None,
    })
}

fn change_equipment_locks(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    guids: &[u64],
    locked: bool,
) -> (bool, Vec<OutboundPacket>) {
    if guids.is_empty()
        || guids.len() > 1024
        || guids
            .iter()
            .any(|guid| !ctx.inventory.get(guid).is_some_and(|item| item.equipment.is_some()))
    {
        return (false, Vec::new());
    }
    let mut changed = Vec::new();
    for &guid in guids {
        if locked {
            state.equip_locks.insert(guid);
        } else {
            state.equip_locks.remove(&guid);
        }
        if let Some(mut item) = ctx.inventory.get(&guid).cloned()
            && let Some(equip) = &mut item.equipment
        {
            equip.is_locked = locked;
            if let Some(reliquary) = &mut equip.reliquary {
                reliquary.is_relic_starred = state.is_relic_starred(guid);
            }
            changed.push(item);
        }
    }
    let out = changed
        .chunks(16)
        .map(|items| {
            OutboundPacket::encode(
                cn::STORE_CHANGE_NOTIFY,
                &cn::StoreChange {
                    store: 1,
                    items: items.to_vec(),
                },
            )
        })
        .collect();
    (true, out)
}

fn owns_material(ctx: &BasicFeatureContext<'_>, id: u32) -> bool {
    if ctx
        .inventory
        .values()
        .any(|item| item.item_id == id && item.material.as_ref().is_some_and(|m| m.count != 0))
    {
        return true;
    }
    cn::profile_resources::loaded().is_some_and(|res| res.widgets.contains_key(&id))
}

fn sanitize_text(input: &str, max_bytes: usize) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.len() > max_bytes {
        return None;
    }
    if trimmed.chars().any(|c| c.is_control() && c != '\n') {
        return None;
    }
    Some(trimmed.to_string())
}

fn valid_birthday(month: u32, day: u32) -> bool {
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 29,
        _ => return false,
    };
    (1..=max_day).contains(&day)
}

fn core_pin(mark: &bf::MapMarkPoint) -> Option<MapPin> {
    if mark.quest_id != 0 {
        return None;
    }
    let pos = mark.pos.as_ref()?;
    Some(MapPin {
        scene: mark.scene_id,
        layer: mark.map_layer_id,
        position: astralia_core::Vec3 {
            x: pos.x,
            y: pos.y,
            z: pos.z,
        },
        name: mark.name.clone(),
        icon: mark.point_type,
        source: mark.from_type,
        monster: mark.monster_id,
        quest: mark.quest_id,
    })
}

fn wire_pin(pin: MapPin) -> bf::MapMarkPoint {
    bf::MapMarkPoint {
        scene_id: pin.scene,
        map_layer_id: pin.layer,
        pos: Some(bf::Vector {
            x: pin.position.x,
            y: pin.position.y,
            z: pin.position.z,
        }),
        name: pin.name,
        point_type: pin.icon,
        from_type: pin.source,
        monster_id: pin.monster,
        quest_id: pin.quest,
    }
}

pub(crate) fn reply_packet_index(request: u16, count: usize) -> Option<usize> {
    match request {
        bf::MARK_MAP_REQ
        | cn::beyond_hall::BEYOND_ENTER_RANDOM_PUBLIC_HALL_REQ
        | cn::beyond_hall::BEYOND_ENTERING_DATA_REQ
        | cn::beyond_hall::BEYOND_MATCH_DOWNLOAD_ENTER_REQ
        | cn::beyond_hall::DOWNLOAD_BEYOND_CHECK_REQ
        | cn::beyond_hall::HALL_EDITMODE_SWITCH_REQ
        | cn::beyond_hall::EDITMODE_SETUP_REQ
        | cn::beyond_hall::HALL_PLAYER_LEAVE_REQ
        | cn::beyond_hall::HALL_SAVE_ARCHIVE_REQ
        | bf::BUY_BATTLE_PASS_LEVEL_REQ
        | bf::ADJUST_WORLD_LEVEL_REQ
        | bf::AVATAR_FETTER_LEVEL_REWARD_REQ
        | ef::GCG_INVITE_LEVEL_TYPE_REQ
        | ef::GCG_CLEAR_REQ
        | ef::GCG_ASK_DUEL_REQ
        | ef::GCG_INIT_FINISH_REQ
        | ef::GCG_SKILL_PREVIEW_ASK_REQ
        | ef::GCG_OPERATION_REQ => (count > 0).then_some(0),
        bf::PLAYER_SET_PAUSE_REQ
        | bf::SET_PLAYER_PROP_REQ
        | bf::EVT_AVATAR_SIT_DOWN_NOTIFY
        | bf::EVT_AVATAR_STAND_UP_NOTIFY
        | ef::BEYOND_SCENE_AVATAR_COSMETIC_UPDATE_NOTIFY
        | bf::ADVENTURE_HANDBOOK_MARK_REQ
        | bf::LOCAL_LEGEND_ID_REQ
        | bf::MARK_TARGET_INVESTIGATION_MONSTER_NOTIFY
        | bf::CHANGE_MAIL_STAR_NOTIFY
        | bf::OFFERING_FINISH_REQ
        | bf::OFFERING_WATCHER_ID_REQ
        | bf::ANECDOTE_TAKE_REWARD_REQ
        | bf::ANECDOTE_NPC_ID_REQ
        | bf::BUY_LEVEL_REQ
        | bf::BATTLE_PASS_PURCHASE_REQ
        | bf::SET_BATTLE_PASS_VIEWED_REQ
        | bf::REPUTATION_REFRESH_REQ
        | bf::REPUTATION_SELECT_REQ
        | bf::REPUTATION_CITY_ID_REQ
        | bf::UNLOCK_MAP_LAYER_GROUP_REQ
        | bf::PLAYER_PROFILE_REQ
        | bf::PLAYER_PROFILE_MENU_REQ
        | bf::UNLOCK_TRANS_POINT_REQ
        | bf::UI_SETTING_INPUT_TYPE_NOTIFY
        | bf::HOME_AVATAR_ALL_FINISH_REWARD_NOTIFY
        | bf::SESSION_FLAG_UPDATE_REQ
        | bf::CHAT_APPLICATION_WARMUP_REQ
        | bf::CLOUDDATA_PICSUPLOADED_REQ
        | bf::CONTROL_EMPTY_REQ
        | bf::SEARCH_MISMATCH_REQ
        | bf::HOME_PING_REQ
        | bf::HOME_CHECK_REQ
        | bf::HOME_ACK_REQ
        | bf::TRIBAL_REPUTATION_REQ
        | bf::TRIBAL_REPUTATION_EXPLORE_ID_REQ
        | bf::REPUTATION_REFRESH_CITY_ID_REQ
        | bf::EVT_ENTITY_START_DIE_END_NOTIFY
        | bf::EVT_DESTROY_GADGET_NOTIFY
        | bf::TAKE_MATERIAL_DELETE_RETURN_REQ
        | bf::ENTER_MAP_LAYER_REQ
        | bf::EXIT_TRANS_POINT_REGION_NOTIFY
        | bf::OBSTACLE_MODIFY_NOTIFY
        | bf::HOME_TRANSFER_REQ
        | bf::PLAYER_EYE_POINT_STATE_NOTIFY
        | bf::SYNTHESIS_CITY_REQ
        | bf::CLIENT_COLLECTOR_DATA_NOTIFY
        | ef::REFORM_FIREWORKS_REQ
        | ef::LAUNCH_FIREWORKS_REQ
        | ef::HIT_TREE_NOTIFY
        | ef::GCG_GAME_BRIEF_SYNC_LOAD_ACK_REQ
        | ef::GCG_GAME_SYNC_LOAD_ACK_REQ
        | ef::OPEN_BLOSSOM_CIRCLE_CAMP_GUIDE_NOTIFY
        | ef::ENTITY_AI_KILL_SELF_NOTIFY => None,
        _ => count.checked_sub(1),
    }
}

fn spawn_widget_gadget(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    material_id: u32,
    gadget_id: u32,
    retract_and_create: bool,
    pos: Option<&bf::Vector>,
    rot: Option<&bf::Vector>,
    out: &mut Vec<OutboundPacket>,
) -> u32 {
    if retract_and_create {
        let old_entities: Vec<u32> = state
            .placed_widget_gadgets
            .iter()
            .filter_map(|(&eid, &(mat, _))| (mat == material_id).then_some(eid))
            .collect();
        for eid in old_entities {
            state.placed_widget_gadgets.remove(&eid);
            out.push(OutboundPacket::encode(
                cn::ENTITY_DISAPPEAR_NOTIFY,
                &cn::EntityDisappear {
                    vision: 2,
                    param: 0,
                    entities: vec![eid],
                },
            ));
            out.push(OutboundPacket::encode(
                bf::WIDGET_GADGET_DESTROY_NOTIFY,
                &bf::WidgetGadgetDestroyNotify { entity_id: eid },
            ));
        }
    }
    if state.placed_widget_gadgets.len() >= 32
        && let Some((&oldest_eid, _)) = state.placed_widget_gadgets.iter().next()
    {
        state.placed_widget_gadgets.remove(&oldest_eid);
        out.push(OutboundPacket::encode(
            cn::ENTITY_DISAPPEAR_NOTIFY,
            &cn::EntityDisappear {
                vision: 2,
                param: 0,
                entities: vec![oldest_eid],
            },
        ));
        out.push(OutboundPacket::encode(
            bf::WIDGET_GADGET_DESTROY_NOTIFY,
            &bf::WidgetGadgetDestroyNotify { entity_id: oldest_eid },
        ));
    }
    let entity_id = state.next_local_gadget_entity();
    let player_at_origin =
        ctx.player_position.axis_a.abs() + ctx.player_position.axis_b.abs() + ctx.player_position.axis_c.abs()
            < 0.05;
    let valid_client_pos = pos.filter(|v| {
        if !(v.x.is_finite() && v.y.is_finite() && v.z.is_finite()) {
            return false;
        }
        if v.x.abs() + v.y.abs() + v.z.abs() < 0.05 {
            return false;
        }
        if player_at_origin {
            return true;
        }
        let dx = v.x - ctx.player_position.axis_a;
        let dy = v.y - ctx.player_position.axis_b;
        let dz = v.z - ctx.player_position.axis_c;
        dx * dx + dy * dy + dz * dz <= 50.0 * 50.0
    });
    let _has_exact_client_pos = valid_client_pos.is_some();
    let position = valid_client_pos.map_or_else(
        || {
            let yaw_rad = ctx.player_rotation.axis_b.to_radians();
            cn::SceneVector {
                axis_a: ctx.player_position.axis_a + yaw_rad.sin() * 1.8,
                axis_b: ctx.player_position.axis_b,
                axis_c: ctx.player_position.axis_c + yaw_rad.cos() * 1.8,
            }
        },
        |v| cn::SceneVector {
            axis_a: v.x,
            axis_b: v.y,
            axis_c: v.z,
        },
    );
    let rotation = rot
        .filter(|v| v.x.is_finite() && v.y.is_finite() && v.z.is_finite())
        .map_or_else(
            || cn::SceneVector {
                axis_a: 0.0,
                axis_b: ctx.player_rotation.axis_b,
                axis_c: 0.0,
            },
            |v| cn::SceneVector {
                axis_a: v.x,
                axis_b: v.y,
                axis_c: v.z,
            },
        );
    state.placed_widget_gadgets.insert(entity_id, (material_id, gadget_id));
    let is_cook_gadget = cn::profile_resources::loaded()
        .and_then(|res| res.scene_gadgets.as_ref().map(|g| g.cook_gadget_id))
        .is_some_and(|cid| cid != 0 && cid == gadget_id)
        || gadget_id == runtime_rules().widget_gadget;
    let entity = cn::world::scene_gadget_entity(
        entity_id,
        gadget_id,
        0,
        0,
        ctx.active_avatar_entity,
        0,
        if is_cook_gadget { 201 } else { 0 },
        0,
        position,
        rotation,
    );
    let (appear_cmd, appear_body) = cn::world::scene_gadget_appear_body(entity);
    out.push(OutboundPacket {
        cmd_id: appear_cmd,
        body: appear_body,
    });
    let entity_ids: Vec<u32> = state
        .placed_widget_gadgets
        .iter()
        .filter_map(|(&eid, &(_, gid))| (gid == gadget_id).then_some(eid))
        .collect();
    out.push(OutboundPacket::encode(
        bf::WIDGET_GADGET_DATA_NOTIFY,
        &bf::WidgetGadgetDataNotify {
            widget_gadget_data: Some(bf::WidgetGadgetData {
                gadget_id,
                gadget_entity_id_list: entity_ids,
            }),
        },
    ));
    entity_id
}

fn emit_follow_widget_ability(
    uid: u32,
    ability_hash: Option<u32>,
    ability_name: Option<&str>,
    enable: bool,
    out: &mut Vec<OutboundPacket>,
) {
    let mut control = cn::enter_scene_info(uid, 0)
        .team
        .and_then(|team| team.control)
        .unwrap_or_default();
    control.embryos.retain(|e| e.id != runtime_rules().widget_embryo);
    if enable && let Some(hash) = ability_hash.filter(|&h| h != 0) {
        control.embryos.push(cn::AbilityEmbryo {
            id: runtime_rules().widget_embryo,
            name_hash: hash,
            override_hash: runtime_rules().override_hash,
        });
    }
    out.push(OutboundPacket::encode(
        cn::ABILITY_CHANGE_NOTIFY,
        &cn::AbilityChangeNotify {
            entity: cn::LOCAL_TEAM_ENTITY,
            control: Some(control),
        },
    ));
    if let Some(name) = ability_name.filter(|s| !s.is_empty()) {
        let invocations = cn::native_abilities::dynamic_ability_toggle(
            cn::LOCAL_TEAM_ENTITY,
            runtime_rules().widget_embryo,
            name,
            enable,
        );
        out.push(OutboundPacket::encode(cn::native_abilities::INVOCATIONS, &invocations));
    }
}

pub fn active_follow_widget_ability_packets(state: &BasicFeatureState, uid: u32) -> Vec<OutboundPacket> {
    let Some(slot) = state.widget_slots.get(&1) else {
        return Vec::new();
    };
    if !slot.is_active || slot.material_id == 0 {
        return Vec::new();
    }
    let Some(widget) = cn::profile_resources::loaded().and_then(|res| res.widgets.get(&slot.material_id).cloned())
    else {
        return Vec::new();
    };
    if !widget.fly_attach || widget.ability_hash == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    emit_follow_widget_ability(
        uid,
        Some(widget.ability_hash),
        (!widget.ability_name.is_empty()).then_some(widget.ability_name.as_str()),
        true,
        &mut out,
    );
    out
}

fn despawn_follow_widget(state: &mut BasicFeatureState, uid: u32, out: &mut Vec<OutboundPacket>) {
    let had_any = state.active_follow_widget_entity.is_some();
    let prev_name = state.active_follow_widget_name.take();
    if let Some((_mat, eid)) = state.active_follow_widget_entity.take()
        && eid != 0
    {
        state.placed_widget_gadgets.remove(&eid);
        out.push(OutboundPacket::encode(
            cn::ENTITY_DISAPPEAR_NOTIFY,
            &cn::EntityDisappear {
                vision: 2,
                param: 0,
                entities: vec![eid],
            },
        ));
        out.push(OutboundPacket::encode(
            bf::WIDGET_GADGET_DESTROY_NOTIFY,
            &bf::WidgetGadgetDestroyNotify { entity_id: eid },
        ));
    }
    if had_any {
        emit_follow_widget_ability(uid, None, prev_name.as_deref(), false, out);
    }
}

fn spawn_follow_widget(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    material_id: u32,
    follow_gadget_id: u32,
    ability_hash: u32,
    ability_name: &str,
    out: &mut Vec<OutboundPacket>,
) {
    despawn_follow_widget(state, ctx.uid, out);
    if ability_hash != 0 {
        emit_follow_widget_ability(
            ctx.uid,
            Some(ability_hash),
            (!ability_name.is_empty()).then_some(ability_name),
            true,
            out,
        );
        state.active_follow_widget_entity = Some((material_id, 0));
        state.active_follow_widget_name = (!ability_name.is_empty()).then(|| ability_name.to_string());
        return;
    }
    if follow_gadget_id == 0 {
        return;
    }
    let eid = spawn_widget_gadget(state, ctx, material_id, follow_gadget_id, false, None, None, out);
    state.active_follow_widget_entity = Some((material_id, eid));
}

fn place_anchor_point(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    material_id: u32,
    gadget_id: u32,
    lasting_time: u32,
    pos: Option<&bf::Vector>,
    rot: Option<&bf::Vector>,
    out: &mut Vec<OutboundPacket>,
) {
    let old_ids: Vec<u32> = state
        .anchor_points
        .iter()
        .filter_map(|(&aid, ap)| (ap.material_id == material_id).then_some(aid))
        .collect();
    for aid in old_ids {
        state.anchor_points.remove(&aid);
        if let Some(eid) = state.anchor_point_entities.remove(&aid) {
            state.placed_widget_gadgets.remove(&eid);
            out.push(OutboundPacket::encode(
                cn::ENTITY_DISAPPEAR_NOTIFY,
                &cn::EntityDisappear {
                    vision: 2,
                    param: 0,
                    entities: vec![eid],
                },
            ));
            out.push(OutboundPacket::encode(
                bf::WIDGET_GADGET_DESTROY_NOTIFY,
                &bf::WidgetGadgetDestroyNotify { entity_id: eid },
            ));
        }
    }
    let anchor_id = state.next_anchor_point_id.max(1);
    state.next_anchor_point_id = anchor_id.wrapping_add(1).max(1);
    let vec_pos = pos.cloned().unwrap_or(bf::Vector {
        x: ctx.player_position.axis_a,
        y: ctx.player_position.axis_b,
        z: ctx.player_position.axis_c,
    });
    let vec_rot = rot.cloned().unwrap_or_default();
    let now_sec = (ctx.now_ms / 1000) as u32;
    let duration = if lasting_time > 0 { lasting_time } else { 604_800 };
    let ap = bf::AnchorPointData {
        pos: Some(vec_pos.clone()),
        scene_id: ctx.scene_id,
        end_time: now_sec.saturating_add(duration),
        rot: Some(vec_rot.clone()),
        material_id,
        anchor_point_id: anchor_id,
    };
    state.anchor_points.insert(anchor_id, ap);
    if gadget_id != 0 {
        let eid = spawn_widget_gadget(
            state,
            ctx,
            material_id,
            gadget_id,
            false,
            Some(&vec_pos),
            Some(&vec_rot),
            out,
        );
        state.anchor_point_entities.insert(anchor_id, eid);
    }
    out.push(OutboundPacket::encode(
        bf::ANCHOR_POINT_DATA_NOTIFY,
        &bf::AnchorPointDataNotify {
            anchor_point_list: state.anchor_points.values().cloned().collect(),
        },
    ));
}

pub(crate) fn scene_anchor_point_appear_packets(
    state: &mut BasicFeatureState,
    scene_id: u32,
    active_avatar_entity: u32,
) -> Vec<OutboundPacket> {
    let mut out = Vec::new();
    let res = cn::profile_resources::loaded();
    let points: Vec<bf::AnchorPointData> = state
        .anchor_points
        .values()
        .filter(|ap| ap.scene_id == scene_id)
        .cloned()
        .collect();
    for ap in points {
        let gadget_id = res
            .as_deref()
            .and_then(|r| r.widgets.get(&ap.material_id))
            .map_or(0, |w| w.gadget_id);
        if gadget_id == 0 {
            continue;
        }
        let eid = state.next_local_gadget_entity();
        state.anchor_point_entities.insert(ap.anchor_point_id, eid);
        let pos = ap.pos.as_ref().map_or_else(cn::spawn_position, |v| cn::SceneVector {
            axis_a: v.x,
            axis_b: v.y,
            axis_c: v.z,
        });
        let rot = ap.rot.as_ref().map_or(
            cn::SceneVector {
                axis_a: 0.0,
                axis_b: 0.0,
                axis_c: 0.0,
            },
            |v| cn::SceneVector {
                axis_a: v.x,
                axis_b: v.y,
                axis_c: v.z,
            },
        );
        let entity = cn::world::widget_gadget_entity(eid, gadget_id, active_avatar_entity, pos, rot);
        let (appear_cmd, appear_body) = cn::world::scene_gadget_appear_body(entity);
        out.push(OutboundPacket {
            cmd_id: appear_cmd,
            body: appear_body,
        });
    }
    out
}

fn build_weapon_skin_notify(state: &BasicFeatureState, now_ms: u64) -> bf::AvatarWeaponSkinDataNotify {
    let skin_ids: Vec<u32> = cn::profile_resources::loaded()
        .and_then(|r| r.cosmetics_extra.as_ref().map(|c| c.weapon_skins.clone()))
        .unwrap_or_default();
    let mut equipped_by_skin: BTreeMap<u32, Vec<u64>> = BTreeMap::new();
    for (&guid, &skin_id) in &state.avatar_weapon_skins {
        if skin_id != 0 {
            equipped_by_skin.entry(skin_id).or_default().push(guid);
        }
    }
    let info_list = skin_ids
        .iter()
        .map(|&skin_id| bf::WeaponSkinInfo {
            weapon_skin_id: skin_id,
            equipped_avatar_guid_list: equipped_by_skin.remove(&skin_id).unwrap_or_default(),
            expire_time: 0,
        })
        .collect();
    bf::AvatarWeaponSkinDataNotify {
        info_list,
        timestamp: now_ms / 1000,
        record_id_list: skin_ids,
    }
}

fn grant_bag_material(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    item_id: u32,
    delta: u32,
) -> Option<cn::StoreItem> {
    grant_bag_material_with_limit(state, ctx.uid, ctx.inventory, item_id, delta, 999_999)
}

pub(crate) fn stack_key(item_id: u32) -> u64 {
    (1_u64 << 20) + u64::from(item_id)
}

pub(crate) fn material_guid(uid: u32, item_id: u32) -> u64 {
    (u64::from(uid) << 32) | (0x4000_0000 + u64::from(item_id))
}

impl BasicFeatureState {
    pub(crate) fn migrate_stack_keys(&mut self, uid: u32) {
        let base = material_guid(uid, 0);
        let old: Vec<_> = self.deleted_item_guids.range(base..base + (1 << 29)).copied().collect();
        for guid in old {
            self.deleted_item_guids.remove(&guid);
            self.deleted_item_guids.insert(stack_key((guid - base) as u32));
        }
    }
}

fn grant_bag_material_with_limit(
    state: &mut BasicFeatureState,
    _uid: u32,
    inventory: &BTreeMap<u64, cn::StoreItem>,
    item_id: u32,
    delta: u32,
    limit: u32,
) -> Option<cn::StoreItem> {
    if item_id == 0 || delta == 0 {
        return None;
    }
    let existing = inventory
        .values()
        .find(|it| it.item_id == item_id && it.material.is_some());
    let guid = existing.map(|it| it.guid).unwrap_or_else(|| stack_key(item_id));
    let current = state
        .item_count_overrides
        .get(&item_id)
        .copied()
        .or_else(|| existing.and_then(|it| it.material.as_ref().map(|m| m.count)))
        .unwrap_or(0);
    let next = current.saturating_add(delta).min(limit);
    state.item_count_overrides.insert(item_id, next);
    state.deleted_item_guids.remove(&guid);
    state.pending_material_grants.push((item_id, delta));
    Some(cn::StoreItem {
        item_id,
        guid,
        material: Some(cn::MaterialItem { count: next }),
        equipment: None,
        beyond_material: None,
        facility: None,
        furniture: None,
        tps_weapon: None,
    })
}

fn grant_wood(
    state: &mut BasicFeatureState,
    uid: u32,
    inventory: &BTreeMap<u64, cn::StoreItem>,
    item_id: u32,
    requested: u32,
) -> Option<(cn::StoreItem, ef::ItemHint)> {
    if astralia_protocol::resource::catalogs::items::is_unpresentable(item_id) {
        return None;
    }
    let Some(limit) = astralia_protocol::resource::catalogs::items::profile_stack_limit(item_id) else {
        return None;
    };
    grant_wood_with_limit(state, uid, inventory, item_id, requested, limit)
}

fn grant_wood_with_limit(
    state: &mut BasicFeatureState,
    uid: u32,
    inventory: &BTreeMap<u64, cn::StoreItem>,
    item_id: u32,
    requested: u32,
    limit: u32,
) -> Option<(cn::StoreItem, ef::ItemHint)> {
    let owned = inventory
        .values()
        .find(|item| item.item_id == item_id && item.material.is_some());
    let current = state
        .item_count_overrides
        .get(&item_id)
        .copied()
        .or_else(|| owned.and_then(|item| item.material.as_ref().map(|material| material.count)))
        .unwrap_or_default();
    let count = requested.min(limit.saturating_sub(current));

    let item = grant_bag_material_with_limit(state, uid, inventory, item_id, count, limit)?;
    let hint = ef::ItemHint {
        item_id,
        count,
        is_new: current == 0,
        guid: item.guid,
    };
    Some((item, hint))
}

#[derive(Clone, Debug)]
pub(crate) struct PendingTreePickup {
    pub item: u32,
    pub entity: u32,
    gadget: u32,
    scene: u32,
    attract_at: u64,
    ready_ms: u64,
    position: cn::SceneVector,
    reason: Option<u32>,
}

impl BasicFeatureState {
    pub(crate) fn next_local_gadget_entity(&mut self) -> u32 {
        let sequence = self.next_widget_gadget_seq.max(1);
        self.next_widget_gadget_seq = sequence.wrapping_add(1).max(1);
        cn::entity_id(4, 0x0040_0000 | (sequence & 0x000F_FFFF))
    }

    pub(crate) fn due_tree_pickup(&mut self, scene: u32, now_ms: u64) -> Option<PendingTreePickup> {
        self.pending_tree_pickups.retain(|pickup| pickup.scene == scene);
        let index = self
            .pending_tree_pickups
            .iter()
            .position(|pickup| pickup.ready_ms <= now_ms)?;
        Some(self.pending_tree_pickups.remove(index))
    }

    pub(crate) fn acknowledge_tree_pickup(
        &mut self,
        scene: u32,
        entity: u32,
        gadget: u32,
        now_ms: u64,
        finish: bool,
    ) -> Option<bool> {
        let pickup = self
            .pending_tree_pickups
            .iter_mut()
            .find(|pickup| pickup.entity == entity)?;
        let accepted =
            pickup.scene == scene && (gadget == 0 || pickup.gadget == gadget) && now_ms >= pickup.attract_at;
        if accepted && finish {
            pickup.ready_ms = pickup.ready_ms.min(now_ms);
        }
        Some(accepted)
    }

    pub(crate) fn finish_tree_pickup(
        &mut self,
        pickup: PendingTreePickup,
        uid: u32,
        inventory: &BTreeMap<u64, cn::StoreItem>,
    ) -> Option<(cn::StoreItem, Vec<OutboundPacket>)> {
        let (item, hint) = grant_wood(self, uid, inventory, pickup.item, 1)?;
        self.extended.wood_harvest_count = self.extended.wood_harvest_count.saturating_add(1);
        let packets = wood_pickup_packets(vec![item.clone()], vec![hint], Some(pickup.position), pickup.reason);
        Some((item, packets))
    }

    pub(crate) fn clear_tree_pickups(&mut self) -> Vec<u32> {
        self.pending_tree_pickups
            .drain(..)
            .map(|pickup| pickup.entity)
            .collect()
    }
}

fn wood_drop_visual(items: Vec<u32>, position: cn::SceneVector) -> OutboundPacket {
    OutboundPacket::encode(
        ef::DROP_HINT_NOTIFY,
        &ef::DropHintNotify {
            entity_id: 0,
            suppress_visual: false,
            item_id_list: items,
            rotation: None,
            position: Some(position),
        },
    )
}

fn wood_pickup_packets(
    items: Vec<cn::StoreItem>,
    hints: Vec<ef::ItemHint>,
    position: Option<cn::SceneVector>,
    reason: Option<u32>,
) -> Vec<OutboundPacket> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut out = vec![OutboundPacket::encode(
        cn::STORE_CHANGE_NOTIFY,
        &cn::StoreChange { store: 1, items },
    )];
    if let Some(reason) = reason {
        out.push(OutboundPacket::encode(
            ef::ITEM_ADD_HINT_NOTIFY,
            &ef::ItemAddHintNotify {
                reason,
                item_list: hints,
                is_position_valid: position.is_some(),
                position,
                ..Default::default()
            },
        ));
    }
    out
}

fn wood_drop_packets(
    items: Vec<cn::StoreItem>,
    hints: Vec<ef::ItemHint>,
    position: Option<cn::SceneVector>,
    reason: Option<u32>,
) -> Vec<OutboundPacket> {
    let mut out = Vec::new();
    if let Some(position) = position.clone().filter(|_| !hints.is_empty()) {
        out.push(wood_drop_visual(
            hints.iter().map(|hint| hint.item_id).collect(),
            position,
        ));
    }
    out.extend(wood_pickup_packets(items, hints, position, reason));
    out
}

pub(crate) fn build_personal_line_all_data(
    ext: &cn::profile_resources::ExtendedGameplayResources,
) -> ef::PersonalLineAllDataRsp {
    let accepted = match &ext.personal_line_presentation {
        Some(ui) => ui.accepted_rows.unwrap_or_else(|| false),
        None => false,
    };
    ef::PersonalLineAllDataRsp {
        retcode: 0,
        personal_entry_id_list: ext.personal_lines.clone(),
        personal_config_id: ext.personal_daily_per_key,
        personal_config_id_list: if accepted {
            ext.personal_lines.clone()
        } else {
            Vec::new()
        },
        can_be_unlocked_personal_line_list: Vec::new(),
        config_id: ext.personal_key_limit,
    }
}

pub(crate) fn build_ice_creature_all_info(
    state: &BasicFeatureState,
    snez: &cn::profile_resources::SnezhnayaContentResources,
    is_login_snapshot: bool,
) -> ef::IceCreatureAllInfoUpdateNotify {
    let selections: Vec<ef::IceCreatureTypeGadget> = snez
        .ice_types
        .iter()
        .filter_map(|t| {
            let (selected_cfg, auto_replace) = state
                .ice_creature_type_gadgets
                .get(&t.id)
                .copied()
                .or_else(|| t.gadgets.first().map(|&g| (g, 1)))?;
            Some(ef::IceCreatureTypeGadget {
                auto_replace,
                r#type: t.id,
                gadget_id: selected_cfg,
            })
        })
        .collect();
    let creature_ids = if !snez.ice_creature_ids.is_empty() {
        snez.ice_creature_ids.clone()
    } else {
        snez.ice_types.iter().map(|t| t.id).collect()
    };
    let mut all_gadgets: BTreeSet<u32> = snez.ice_gadgets.iter().copied().collect();
    all_gadgets.extend(snez.ice_skin_gadgets.iter().copied());
    let all_gadgets_vec: Vec<u32> = all_gadgets.into_iter().collect();
    let scene_entries: Vec<ef::IceCreatureSceneIdEntry> = if !snez.gauges.ice_creature_scenes.is_empty() {
        snez.gauges
            .ice_creature_scenes
            .iter()
            .map(|&sid| ef::IceCreatureSceneIdEntry {
                scene_id: sid,
                scene_id_list: Vec::new(),
            })
            .collect()
    } else {
        Vec::new()
    };
    ef::IceCreatureAllInfoUpdateNotify {
        type_gadget_list: selections,
        scene_id_entry_list: scene_entries,
        creature_gadget_id_list: all_gadgets_vec,
        flag: !is_login_snapshot,
        ice_creature_id_list: creature_ids,
        unread_id_list: Vec::new(),
        is_ice_creature_all_info: is_login_snapshot,
    }
}

fn build_coop_data_notify(ext: &cn::profile_resources::ExtendedGameplayResources) -> ef::CoopDataNotify {
    let chapter_list: Vec<ef::CoopChapter> = if !ext.coop_chapters_full.is_empty() {
        ext.coop_chapters_full
            .iter()
            .map(|ch| {
                let seen_ending_map: HashMap<u32, u32> =
                    ch.ending_ids.iter().copied().map(|eid| (eid, 1u32)).collect();
                let coop_point_list: Vec<ef::CoopPoint> = ch
                    .point_ids
                    .iter()
                    .copied()
                    .map(|pid| ef::CoopPoint {
                        state: 2,
                        id: pid,
                        self_confidence: 100,
                    })
                    .collect();
                let coop_reward_list: Vec<ef::CoopReward> = ch
                    .reward_ids
                    .iter()
                    .copied()
                    .map(|rid| ef::CoopReward { id: rid, state: 2 })
                    .collect();
                let coop_cg_list: Vec<ef::CoopCg> = ch
                    .cg_ids
                    .iter()
                    .copied()
                    .map(|cid| ef::CoopCg {
                        id: cid,
                        is_unlock: true,
                    })
                    .collect();
                let finish_cnt = ch.ending_ids.len() as u32;
                ef::CoopChapter {
                    seen_ending_map,
                    coop_reward_list,
                    coop_entry_id_list: ch.ending_ids.clone(),
                    coop_group_id_list: ch.point_ids.clone(),
                    state: 3,
                    coop_point_list,
                    coop_config_id_list: ch.cg_ids.clone(),
                    id: ch.id,
                    coop_cg_list,
                    coop_entry_id: finish_cnt,
                    coop_config_id: finish_cnt,
                }
            })
            .collect()
    } else {
        ext.coop_chapters
            .iter()
            .copied()
            .map(|id| ef::CoopChapter {
                id,
                state: 3,
                ..Default::default()
            })
            .collect()
    };
    ef::CoopDataNotify {
        cur_coop_point: 0,
        viewed_chapter_list: ext.coop_chapters.clone(),
        is_have_progress: false,
        chapter_list,
    }
}

fn build_quest_event_archive_notify(
    ext: &cn::profile_resources::ExtendedGameplayResources,
) -> ef::QuestEventArchiveInfoUpdateNotify {
    let items: Vec<ef::QuestEventArchive> = ext
        .quest_event_archives
        .iter()
        .copied()
        .map(|id| ef::QuestEventArchive {
            state: ef::QUEST_EVENT_ARCHIVE_FINISH,
            quest_event_archive_id: id,
        })
        .collect();
    ef::QuestEventArchiveInfoUpdateNotify {
        quest_event_archive_info: Some(ef::QuestEventArchiveInfo {
            quest_event_archive: items,
        }),
    }
}

fn handbook_target(
    monster: &cn::profile_resources::InvestigationMonsterEntry,
    ctx: &BasicFeatureContext<'_>,
) -> Option<cn::profile_resources::InvestigationMonsterLocation> {
    let Some(locations) = &monster.locations else {
        return (monster.scene_id != 0).then_some(cn::profile_resources::InvestigationMonsterLocation {
            scene_id: monster.scene_id,
            group_id: monster.group_id,
            monster_id: monster.monster_id,
            level: monster.level,
            position: [monster.x, monster.y, monster.z],
        });
    };
    let p = &ctx.player_position;
    let distance = |loc: &cn::profile_resources::InvestigationMonsterLocation| {
        let [x, y, z] = loc.position;
        (p.axis_a - x).powi(2) + (p.axis_b - y).powi(2) + (p.axis_c - z).powi(2)
    };
    locations
        .iter()
        .filter(|loc| loc.scene_id == ctx.scene_id)
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .or_else(|| locations.first())
        .cloned()
}

fn investigation_snapshots(
    _state: &BasicFeatureState,
    resources: &cn::profile_resources::InvestigationsResources,
) -> Vec<OutboundPacket> {
    let investigation_list: Vec<bf::Investigation> = resources
        .investigations
        .iter()
        .map(|chapter| {
            let total = chapter.total_progress.max(1);
            bf::Investigation {
                id: chapter.id,
                progress: total,
                total_progress: total,
                state: 3,
            }
        })
        .collect();
    let investigation_target_list: Vec<bf::InvestigationTarget> = resources
        .targets
        .iter()
        .map(|target| {
            let total = target.total_progress.max(1);
            bf::InvestigationTarget {
                quest_id: target.quest_id,
                investigation_id: target.investigation_id,
                progress: total,
                total_progress: total,
                state: 3,
            }
        })
        .collect();
    vec![OutboundPacket::encode(
        bf::PLAYER_INVESTIGATION_ALL_INFO_NOTIFY,
        &bf::PlayerInvestigationAllInfoNotify {
            investigation_list,
            investigation_target_list,
        },
    )]
}

pub(crate) fn dialogue_prerequisites(talk: u32) -> Vec<OutboundPacket> {
    let Some(resources) = cn::profile_resources::loaded() else {
        return Vec::new();
    };
    let Some(links) = resources
        .all_quests
        .as_ref()
        .and_then(|quests| quests.gallant_dialogue_quests.get(&talk))
    else {
        return Vec::new();
    };
    let Some(legends) = resources.local_legends.as_ref() else {
        return Vec::new();
    };
    let parents: Vec<_> = legends
        .prerequisite_quests
        .iter()
        .filter(|q| {
            links
                .iter()
                .any(|&(sub, parent)| q.parent == parent && q.children.contains(&sub))
        })
        .map(|q| cn::quests::ParentQuest {
            parent_quest_id: q.parent,
            parent_quest_state: 1,
            is_finished: true,
            children: q
                .children
                .iter()
                .map(|&sub| cn::quests::ChildQuest::finished(sub, resources.all_quests.as_ref()))
                .collect(),
            ..Default::default()
        })
        .collect();

    vec![
        OutboundPacket::encode(
            cn::quests::FINISHED_PARENT_QUEST_UPDATE_NOTIFY,
            &cn::quests::FinishedParentQuestUpdates { parents },
        ),
        gallant_path_snapshot(legends),
    ]
}

pub(crate) fn dialogue_packets(state: &mut BasicFeatureState, talk_id: u32, _now_ms: u64) -> Vec<OutboundPacket> {
    let Some(resources) = cn::profile_resources::loaded() else {
        return Vec::new();
    };
    let Some(dialogue) = resources.reputation.as_ref() else {
        return Vec::new();
    };
    let mut packets = Vec::new();
    if let Some(&city_id) = dialogue.talk_cities.get(&talk_id)
        && dialogue.cities.iter().any(|city| city.city_id == city_id)
    {
        state.reputation_dialogue_city = Some(city_id);
        packets.push(reputation_summary(dialogue));
    }
    if dialogue.forge_talk_ids.contains(&talk_id)
        && let Some(recipes) = resources.recipes.as_ref()
        && !recipes.forge_ids.is_empty()
    {
        packets.push(forge_snapshot(state, recipes));
    }
    if dialogue.gallant_path_talk_ids.contains(&talk_id)
        && !resources
            .all_quests
            .as_ref()
            .is_some_and(|q| q.gallant_dialogue_quests.contains_key(&talk_id))
        && let Some(legends) = resources.local_legends.as_ref()
    {
        packets.push(gallant_path_snapshot(legends));
    }
    packets
}

fn reputation_summary(resources: &cn::profile_resources::ReputationResources) -> OutboundPacket {
    OutboundPacket::encode(
        bf::CITY_REPUTATION_DATA_NOTIFY,
        &bf::CityReputationDataNotify {
            simple_info_list: resources
                .cities
                .iter()
                .map(|city| bf::CityReputationSimpleInfo {
                    city_id: city.city_id,
                    level: city.max_level.max(1),
                })
                .collect(),
        },
    )
}

fn forge_snapshot(state: &BasicFeatureState, recipes: &cn::profile_resources::RecipesResources) -> OutboundPacket {
    OutboundPacket::encode(
        bf::FORGE_DATA_NOTIFY,
        &bf::ForgeDataNotify {
            forge_id_list: recipes
                .forge_ids
                .iter()
                .copied()
                .filter(|&forge_id| forge_unlocked(state, recipes, forge_id))
                .collect(),
            max_queue_num: 4,
            forge_queue_map: state
                .forge_queues
                .iter()
                .map(|(&id, data)| (id, data.clone()))
                .collect(),
        },
    )
}

fn forge_unlocked(
    state: &BasicFeatureState,
    recipes: &cn::profile_resources::RecipesResources,
    forge_id: u32,
) -> bool {
    state.learned_forge_ids.contains(&forge_id)
        || !recipes.forge_blueprints.values().any(|&locked| locked == forge_id)
}

pub(crate) fn forge_blueprint(item_id: u32) -> Option<u32> {
    cn::profile_resources::loaded()?
        .recipes
        .as_ref()?
        .forge_blueprints
        .get(&item_id)
        .copied()
}

fn learn_forge_blueprint(
    state: &mut BasicFeatureState,
    item: &cn::StoreItem,
    forge_id: u32,
    count: u32,
) -> Result<[OutboundPacket; 2], &'static str> {
    if count != 1 {
        return Err("");
    }
    if state.learned_forge_ids.contains(&forge_id) {
        return Err("");
    }
    let Some(remaining) = item
        .material
        .as_ref()
        .and_then(|material| material.count.checked_sub(1))
    else {
        return Err("");
    };
    let inventory = if remaining == 0 {
        state.deleted_item_guids.insert(item.guid);
        OutboundPacket::encode(
            cn::STORE_DELETE_NOTIFY,
            &cn::StoreDelete {
                store: 1,
                guids: vec![item.guid],
            },
        )
    } else {
        let mut updated = item.clone();
        updated.material = Some(cn::MaterialItem { count: remaining });
        OutboundPacket::encode(
            cn::STORE_CHANGE_NOTIFY,
            &cn::StoreChange {
                store: 1,
                items: vec![updated],
            },
        )
    };
    state.item_count_overrides.insert(item.item_id, remaining);
    state.learned_forge_ids.insert(forge_id);
    Ok([
        inventory,
        OutboundPacket::encode(
            bf::FORGE_FORMULA_DATA_NOTIFY,
            &ef::ForgeFormulaDataNotify {
                forge_id,
                is_locked: false,
            },
        ),
    ])
}

pub(crate) fn mare_watcher(id: u32) -> bool {
    cn::profile_resources::loaded().is_some_and(|res| {
        res.local_legends.as_ref().is_some_and(|data| {
            data.legends
                .iter()
                .any(|l| l.watcher_ids.contains(&id) && l.models().next().is_some())
        })
    })
}

fn mare_reward(id: u32) -> Option<BTreeMap<u32, u32>> {
    let res = cn::profile_resources::loaded()?;
    let items = res.local_legends.as_ref()?.watcher_rewards.get(&id)?;
    let mut totals = BTreeMap::<u32, u32>::new();
    for &(item, count) in items {
        if item == 0 || count == 0 {
            return None;
        }
        let value = totals.entry(item).or_default();
        *value = value.checked_add(count)?;
    }
    (!totals.is_empty()).then_some(totals)
}

impl BasicFeatureState {
    pub(crate) fn mare_progress(&self, id: u32) -> ef::UpdateWorldWatcherNotify {
        ef::UpdateWorldWatcherNotify {
            watcher_info: Some(ef::WorldWatcherInfo {
                watcher_id: id,
                total_progress: 1,
                cur_progress: u32::from(self.mare_completed.contains(&id)),
                is_taken_reward: self.mare_claimed.contains(&id),
            }),
        }
    }
}

fn gallant_path_snapshot(legends: &cn::profile_resources::LocalLegendsResources) -> OutboundPacket {
    OutboundPacket::encode(
        bf::GALLANT_PATH_INFO_NOTIFY,
        &bf::GallantPathInfoNotify {
            gallant_path_info: Some(bf::GallantPathInfo {
                finished_local_legend_group_reward_id_list: Vec::new(),
                unlocked_local_legend_group_id_list: legends.groups.iter().map(|group| group.id).collect(),
                taken_local_legend_group_reward_id_list: Vec::new(),
                seen_local_legend_id_list: legends.legends.iter().map(|legend| legend.id).collect(),
            }),
        },
    )
}

fn offering_data_notify_packet(state: &BasicFeatureState, offerings: &BTreeMap<u32, u32>) -> OutboundPacket {
    OutboundPacket::encode(
        bf::PLAYER_OFFERING_DATA_NOTIFY,
        &bf::PlayerOfferingDataNotify {
            offering_data_list: offerings
                .iter()
                .map(|(&offering_id, &max_level)| {
                    let cur = state
                        .offerings_level
                        .get(&offering_id)
                        .copied()
                        .unwrap_or(max_level)
                        .max(max_level);
                    bf::PlayerOfferingData {
                        is_first_interact: false,
                        is_new_max_level: false,
                        taken_level_reward_list: (1..=cur).collect(),
                        level: cur,
                        offering_id,
                    }
                })
                .collect(),
        },
    )
}

fn synthesis_unlock_packets<'a>(
    recipes: impl IntoIterator<Item = &'a cn::profile_resources::CombineResourceEntry>,
) -> Vec<OutboundPacket> {
    recipes
        .into_iter()
        .filter(|recipe| !recipe.is_default_show)
        .map(|recipe| {
            OutboundPacket::encode(
                bf::COMBINE_FORMULA_DATA_NOTIFY,
                &bf::CombineFormulaDataNotify {
                    combine_id: recipe.id,
                    is_locked: false,
                },
            )
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct GcgTavernInvitation {
    pub sequence: Option<u32>,
    pub scene: u32,
    pub seat: u32,
    pub character: u32,
    pub avatar: u32,
    pub element_type: u32,
    pub level: u32,
}

pub(crate) fn gcg_invitation_destination(
    resources: &cn::profile_resources::GcgDeckResources,
    req: &bf::GcgtcInviteReq,
    scene: u32,
    sequence: u32,
) -> Option<(GcgTavernInvitation, astralia_core::domain::TransferPoint)> {
    let location = resources.invitation_location.as_ref()?;
    let avatar = *resources.invitation_avatars.get(&req.character_id)?;
    if scene != location.scene
        || !resources
            .invitation_levels
            .get(&req.character_id)?
            .contains(&req.level_id)
    {
        return None;
    }
    let element_type = resources
        .invitation_elements
        .get(&req.character_id)
        .copied()
        .unwrap_or(0);
    let vector = |[x, y, z]: [f32; 3]| astralia_core::Vec3 { x, y, z };
    Some((
        GcgTavernInvitation {
            sequence: Some(sequence),
            scene,
            seat: location.seat,
            character: req.character_id,
            avatar,
            element_type,
            level: req.level_id,
        },
        astralia_core::domain::TransferPoint {
            scene,
            point: 0,
            position: vector(location.player_position),
            rotation: vector(location.player_rotation),
        },
    ))
}

impl GcgTavernInvitation {
    pub(crate) fn scene_packets(self, weekly_guests: &[bf::GcgTavernNpcInfo]) -> [OutboundPacket; 2] {
        [
            OutboundPacket::encode(
                bf::GCG_TAVERN_NPC_INFO_NOTIFY,
                &bf::GcgTavernNpcInfoNotify {
                    gcg_tavern_npc_info_list: weekly_guests.to_vec(),
                    main_gcg_tavern_npc_info_list: Vec::new(),
                    character_npc: None,
                },
            ),
            OutboundPacket::encode(
                bf::GCGTC_TAVERN_INFO_NOTIFY,
                &bf::GcgtcTavernInfoNotify {
                    show_invited_avatar: true,
                    level_id: self.level,
                    is_owner_in_duel: false,
                    element_type: self.element_type,
                    avatar_id: self.avatar,
                    character_id: self.character,
                    point_id: self.seat,
                },
            ),
        ]
    }
}

pub(crate) fn roll_weekly_gcg_guests(
    cards: &cn::profile_resources::GcgDeckResources,
) -> (Vec<bf::GcgTavernNpcInfo>, Vec<ef::GCGWeekChallengeInfo>) {
    if cards.week_guests.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut rng = rand::rng();
    let mut chars: Vec<_> = cards.week_guests.iter().filter(|g| g.is_character).collect();
    let mut npcs: Vec<_> = cards.week_guests.iter().filter(|g| !g.is_character).collect();
    chars.shuffle(&mut rng);
    npcs.shuffle(&mut rng);

    let mut chosen = Vec::with_capacity(4);
    if let Some(first_char) = chars.first().copied() {
        chosen.push(first_char);
    }
    let mut rest: Vec<_> = npcs.into_iter().chain(chars.into_iter().skip(1)).collect();
    rest.shuffle(&mut rng);
    for guest in rest {
        if chosen.len() >= 4 {
            break;
        }
        if !chosen.iter().any(|g| g.id == guest.id || g.npc_id == guest.npc_id) {
            chosen.push(guest);
        }
    }

    let mut sit_pool = cards.tavern_sit_points.clone();
    let mut stand_pool = cards.tavern_stand_points.clone();
    sit_pool.shuffle(&mut rng);
    stand_pool.shuffle(&mut rng);
    let mut used_points = BTreeSet::new();
    let mut tavern_npcs = Vec::with_capacity(chosen.len());
    let mut challenges = Vec::with_capacity(chosen.len());
    for guest in chosen {
        let point = if guest.use_stand_point {
            stand_pool
                .iter()
                .chain(sit_pool.iter())
                .copied()
                .find(|p| used_points.insert(*p))
        } else {
            sit_pool
                .iter()
                .chain(stand_pool.iter())
                .copied()
                .find(|p| used_points.insert(*p))
        };
        let Some(scene_point_id) = point else {
            continue;
        };
        tavern_npcs.push(bf::GcgTavernNpcInfo {
            id: guest.id,
            level_id: guest.level_id,
            scene_point_id,
        });
        challenges.push(ef::GCGWeekChallengeInfo {
            npc_id: guest.npc_id,
            unlock_time: 0,
            is_finished: false,
        });
    }
    (tavern_npcs, challenges)
}

pub(crate) const BLOSSOM_TASK_ID_BASE: u32 = 0x8000_0000;
pub(crate) const BLOSSOM_SCHEDULE_INIT: u32 = 1;
pub(crate) const BLOSSOM_SCHEDULE_IN_PROGRESS: u32 = 2;
pub(crate) const BLOSSOM_SCHEDULE_REWARD: u32 = 3;

#[derive(Clone, Debug)]
pub(crate) struct ActiveBlossomCamp {
    pub circle_camp_id: u32,
    pub city_id: u32,
    pub scene_id: u32,
    pub refresh_id: u32,
    pub group_id: u32,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub operator_config_id: u32,
    pub operator_gadget_id: u32,
    pub operator_entity: Option<u32>,
    pub reward_entity: Option<u32>,
    pub reward_gadget_id: u32,
    pub refresh_type: u32,
    pub start_option: u32,
    pub ready_state: u32,
    pub active_state: u32,
    pub resin: u32,
    pub reward_id: u32,
    pub monster_level: u32,
    pub is_guide_opened: bool,
    pub state: u32,
    pub finish_progress: u32,
    pub progress: u32,
    pub monsters: Vec<cn::profile_resources::BlossomMonsterEntry>,
}

impl ActiveBlossomCamp {
    fn task_id(&self) -> u32 {
        BLOSSOM_TASK_ID_BASE | self.circle_camp_id
    }
}

fn build_active_blossom_camp(
    camp: &cn::profile_resources::BlossomCampEntry,
    refresh: &cn::profile_resources::BlossomRefreshEntry,
    resources: &cn::profile_resources::BlossomCampResources,
    state: &BasicFeatureState,
) -> Option<ActiveBlossomCamp> {
    let world_level = state.world_level;
    let wl_idx = (world_level as usize).min(refresh.preview_rewards.len().saturating_sub(1));
    let reward_id = refresh.preview_rewards.get(wl_idx).copied().unwrap_or(0);
    let (operator_gadget_id, operator) = if refresh.kind == "scoin" {
        (camp.scoin_gadget_id, camp.scoin_operator.as_ref())
    } else {
        (camp.exp_gadget_id, camp.exp_operator.as_ref())
    };
    let (operator_config_id, position, rotation) = operator
        .map(|op| (op.config_id, op.position, op.rotation))
        .unwrap_or((camp.operator_config_id, camp.position, camp.rotation));
    if camp.circle_camp_id >= BLOSSOM_TASK_ID_BASE
        || camp.scene_id == 0
        || operator_gadget_id == 0
        || operator_config_id == 0
        || camp.start_option == 0
        || resources.ready_state == 0
        || resources.active_state == 0
    {
        return None;
    }
    let base_level = camp.monsters.iter().map(|monster| monster.level).max()?.max(1);
    let base_level = u16::try_from(base_level).ok()?;
    let monster_level = state
        .blossom_placement_catalog
        .as_ref()
        .map_or(base_level, |catalog| catalog.monster_level(base_level, world_level));
    Some(ActiveBlossomCamp {
        circle_camp_id: camp.circle_camp_id,
        city_id: camp.city_id,
        scene_id: camp.scene_id,
        refresh_id: refresh.refresh_id,
        group_id: camp.group_id,
        position,
        rotation,
        operator_config_id,
        operator_gadget_id,
        operator_entity: None,
        reward_entity: None,
        reward_gadget_id: refresh.chest_gadget_id,
        refresh_type: refresh.refresh_type,
        start_option: camp.start_option,
        ready_state: resources.ready_state,
        active_state: resources.active_state,
        resin: refresh.resin,
        reward_id,
        monster_level: u32::from(monster_level),
        is_guide_opened: false,
        state: BLOSSOM_SCHEDULE_INIT,
        finish_progress: camp.monsters.len() as u32,
        progress: 0,
        monsters: camp.monsters.clone(),
    })
}

pub(crate) fn roll_regional_blossoms(
    state: &mut BasicFeatureState,
    resources: &cn::profile_resources::BlossomCampResources,
) {
    let mut rng = rand::rng();
    let mut camps_by_city: BTreeMap<u32, Vec<&cn::profile_resources::BlossomCampEntry>> = BTreeMap::new();
    for camp in &resources.camps {
        if camp.monsters.is_empty() {
            continue;
        }
        camps_by_city.entry(camp.city_id).or_default().push(camp);
    }
    let mut refreshes_by_city: BTreeMap<u32, Vec<&cn::profile_resources::BlossomRefreshEntry>> = BTreeMap::new();
    for r in &resources.refreshes {
        refreshes_by_city.entry(r.city_id).or_default().push(r);
    }
    let mut active = Vec::new();
    for (city_id, refreshes) in refreshes_by_city {
        let Some(city_camps) = camps_by_city.get_mut(&city_id) else {
            continue;
        };
        if city_camps.is_empty() {
            continue;
        }
        city_camps.shuffle(&mut rng);
        let mut used_camp_ids = BTreeSet::new();
        let mut kinds = ["scoin", "exp"];
        kinds.shuffle(&mut rng);
        for kind in kinds {
            let Some(refresh) = refreshes.iter().find(|r| r.kind == kind) else {
                continue;
            };
            let chosen = city_camps
                .iter()
                .filter(|camp| !used_camp_ids.contains(&camp.circle_camp_id))
                .find_map(|camp| build_active_blossom_camp(camp, refresh, resources, state));
            if let Some(camp) = chosen {
                used_camp_ids.insert(camp.circle_camp_id);
                active.push(camp);
            }
        }
    }
    state.active_blossoms = active;
    state.completed_blossom_camps.clear();
}

pub(crate) fn blossom_brief_infos(state: &BasicFeatureState) -> Vec<ef::BlossomBriefInfo> {
    state
        .active_blossoms
        .iter()
        .map(|camp| ef::BlossomBriefInfo {
            scene_id: camp.scene_id,
            circle_camp_id: camp.circle_camp_id,
            monster_level: camp.monster_level,
            map_layer_id: 0,
            is_guide_opened: camp.is_guide_opened,
            city_id: camp.city_id,
            state: camp.state,
            resin: camp.resin,
            reward_id: camp.reward_id,
            pos: Some(bf::Vector {
                x: camp.position[0],
                y: camp.position[1],
                z: camp.position[2],
            }),
            refresh_id: camp.refresh_id,
        })
        .collect()
}

pub(crate) fn blossom_sync_packets(state: &BasicFeatureState) -> Vec<OutboundPacket> {
    let brief_info_list = blossom_brief_infos(state);
    if brief_info_list.is_empty() {
        return Vec::new();
    }
    vec![
        OutboundPacket::encode(
            ef::BLOSSOM_BRIEF_INFO_NOTIFY,
            &ef::BlossomBriefInfoNotify {
                brief_info_list: brief_info_list.clone(),
            },
        ),
        OutboundPacket::encode(
            ef::WORLD_OWNER_BLOSSOM_BRIEF_INFO_NOTIFY,
            &ef::WorldOwnerBlossomBriefInfoNotify { brief_info_list },
        ),
    ]
}

fn build_blossom_lua_script(camp: &ActiveBlossomCamp) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    let _ = writeln!(s, "local base_info = {{ group_id = {} }}", camp.group_id);
    s.push_str("monsters = {\n");
    for m in &camp.monsters {
        let _ = writeln!(
            s,
            "  {{ config_id = {}, monster_id = {}, pos = {{ x = {:.3}, y = {:.3}, z = {:.3} }}, rot = {{ x = {:.3}, y = {:.3}, z = {:.3} }}, level = {} }},",
            m.config_id,
            m.monster_id,
            m.position[0],
            m.position[1],
            m.position[2],
            m.rotation[0],
            m.rotation[1],
            m.rotation[2],
            m.level.max(1)
        );
    }
    s.push_str("}\nnpcs = {}\ngadgets = {\n");
    let _ = writeln!(
        s,
        "  {{ config_id = {}, gadget_id = {}, pos = {{ x = {:.3}, y = {:.3}, z = {:.3} }}, rot = {{ x = {:.3}, y = {:.3}, z = {:.3} }}, level = 1 }},",
        camp.operator_config_id,
        camp.operator_gadget_id,
        camp.position[0],
        camp.position[1],
        camp.position[2],
        camp.rotation[0],
        camp.rotation[1],
        camp.rotation[2]
    );
    s.push_str("}\nregions = {}\n");
    let _ = writeln!(
        s,
        "triggers = {{\n  {{ config_id = 1, name = \"BLOSSOM_CREATE\", event = EventType.EVENT_GADGET_CREATE, source = \"\", condition = \"\", action = \"action_BLOSSOM_CREATE\" }},\n  {{ config_id = 2, name = \"BLOSSOM_START\", event = EventType.EVENT_SELECT_OPTION, source = \"\", condition = \"\", action = \"action_BLOSSOM_START\" }}\n}}"
    );
    s.push_str("variables = { { config_id = 1, name = \"started\", value = 0 } }\ninit_config = { suite = 1, end_suite = 0, rand_suite = false }\n");
    let m_ids: Vec<String> = camp.monsters.iter().map(|m| m.config_id.to_string()).collect();
    let _ = writeln!(
        s,
        "suites = {{\n  {{ monsters = {{}}, gadgets = {{ {} }}, regions = {{}}, triggers = {{ \"BLOSSOM_CREATE\", \"BLOSSOM_START\" }} }},\n  {{ monsters = {{ {} }}, gadgets = {{}}, regions = {{}}, triggers = {{}} }}\n}}",
        camp.operator_config_id,
        m_ids.join(", ")
    );
    let _ = writeln!(
        s,
        "function action_BLOSSOM_CREATE(context, evt)\n  if ScriptLib.GetGroupVariableValue(context, \"started\") == 0 then\n    ScriptLib.SetWorktopOptionsByGroupId(context, {group}, {config}, {{ {option} }})\n  else\n    ScriptLib.SetGadgetStateByConfigId(context, {config}, {active})\n    ScriptLib.AddExtraGroupSuite(context, {group}, 2)\n  end\n  return 0\nend",
        group = camp.group_id,
        config = camp.operator_config_id,
        option = camp.start_option,
        active = camp.active_state
    );
    let _ = writeln!(
        s,
        "function action_BLOSSOM_START(context, evt)\n  if evt.param1 ~= {config} or evt.param2 ~= {option} or ScriptLib.GetGroupVariableValue(context, \"started\") ~= 0 then return 0 end\n  ScriptLib.SetGroupVariableValue(context, \"started\", 1)\n  ScriptLib.DelWorktopOptionByGroupId(context, {group}, {config}, {option})\n  ScriptLib.SetGadgetStateByConfigId(context, {config}, {active})\n  ScriptLib.AddExtraGroupSuite(context, {group}, 2)\n  return 0\nend",
        group = camp.group_id,
        config = camp.operator_config_id,
        option = camp.start_option,
        active = camp.active_state
    );
    s
}

pub(crate) fn blossom_encounters(state: &BasicFeatureState) -> Vec<astralia_core::domain::DailyEncounter> {
    state
        .active_blossoms
        .iter()
        .filter(|camp| camp.state != BLOSSOM_SCHEDULE_REWARD)
        .map(|camp| {
            let task = camp.task_id();
            let mut group_scripts = BTreeMap::new();
            group_scripts.insert(
                camp.group_id,
                std::sync::Arc::<str>::from(build_blossom_lua_script(camp)),
            );
            let objects = vec![astralia_core::domain::DailyObjectPlacement::Gadget {
                id: camp.operator_gadget_id,
                group: camp.group_id,
                config: camp.operator_config_id,
                state: if camp.state == BLOSSOM_SCHEDULE_IN_PROGRESS {
                    camp.active_state
                } else {
                    camp.ready_state
                },
                position: astralia_core::Vec3 {
                    x: camp.position[0],
                    y: camp.position[1],
                    z: camp.position[2],
                },
                rotation: astralia_core::Vec3 {
                    x: camp.rotation[0],
                    y: camp.rotation[1],
                    z: camp.rotation[2],
                },
                route_id: 0,
                start_route: false,
            }];
            astralia_core::domain::DailyEncounter {
                task,
                commission: None,
                scene: camp.scene_id,
                center: astralia_core::Vec3 {
                    x: camp.position[0],
                    y: camp.position[1],
                    z: camp.position[2],
                },
                radius: 150.0,
                exit_radius: 210.0,
                monsters: Vec::new(),
                objects,
                group_scripts,
                routes: BTreeMap::new(),
                target_gadget_id: None,
                challenge_mode: true,
                regions: Vec::new(),
            }
        })
        .collect()
}

pub(crate) fn blossom_schedule_packet(camp: &ActiveBlossomCamp) -> OutboundPacket {
    OutboundPacket::encode(
        ef::WORLD_OWNER_BLOSSOM_SCHEDULE_INFO_NOTIFY,
        &ef::WorldOwnerBlossomScheduleInfoNotify {
            schedule_info: Some(ef::BlossomScheduleInfo {
                round: 1,
                finish_progress: camp.finish_progress,
                circle_camp_id: camp.circle_camp_id,
                progress: camp.progress,
                state: camp.state,
                refresh_id: camp.refresh_id,
            }),
        },
    )
}

pub(crate) fn complete_blossom_camp(
    state: &mut BasicFeatureState,
    task_id: u32,
    scene: u32,
) -> Option<OutboundPacket> {
    let camp = state.active_blossoms.iter_mut().find(|camp| {
        camp.task_id() == task_id && camp.scene_id == scene && camp.state != BLOSSOM_SCHEDULE_REWARD
    })?;
    camp.state = BLOSSOM_SCHEDULE_REWARD;
    camp.progress = camp.finish_progress;
    Some(blossom_schedule_packet(camp))
}

pub(crate) fn record_blossom_defeat(
    state: &mut BasicFeatureState,
    task: u32,
    scene: u32,
) -> Option<OutboundPacket> {
    let camp = state.active_blossoms.iter_mut().find(|camp| {
        camp.task_id() == task && camp.scene_id == scene && camp.state == BLOSSOM_SCHEDULE_IN_PROGRESS
    })?;
    camp.progress = (camp.progress + 1).min(camp.finish_progress);
    Some(blossom_schedule_packet(camp))
}

pub(crate) fn rotate_blossom_camp(
    state: &mut BasicFeatureState,
    resources: &cn::profile_resources::BlossomCampResources,
    idx: usize,
) {
    let finished = state.active_blossoms[idx].clone();
    state.completed_blossom_camps.insert(finished.circle_camp_id);
    let mut rng = rand::rng();
    let other_active_ids: BTreeSet<u32> = state.active_blossoms.iter().map(|c| c.circle_camp_id).collect();
    let mut candidates: Vec<_> = resources
        .camps
        .iter()
        .filter(|c| {
            c.city_id == finished.city_id
                && !other_active_ids.contains(&c.circle_camp_id)
                && !state.completed_blossom_camps.contains(&c.circle_camp_id)
        })
        .collect();
    candidates.shuffle(&mut rng);
    if let Some(refresh) = resources.refreshes.iter().find(|r| r.refresh_id == finished.refresh_id)
        && let Some(next) = candidates
            .into_iter()
            .find_map(|camp| build_active_blossom_camp(camp, refresh, resources, state))
    {
        state.active_blossoms[idx] = next;
    } else {
        state.active_blossoms.remove(idx);
    }
}

fn blossom_resin_at(
    state: &BasicFeatureState,
    resources: &cn::profile_resources::BlossomCampResources,
    now: u64,
) -> Option<SavedBlossomResin> {
    let interval = resources
        .resin_recharge_seconds
        .checked_mul(1000)
        .filter(|&period| period != 0)?;
    let cap = u32::try_from(cn::bootstrap_properties().get(&cn::PROP_PLAYER_RESIN)?.value).ok()?;
    let mut value = state.blossom_resin.clone().unwrap_or(SavedBlossomResin {
        balance: cap,
        ..Default::default()
    });
    if value.next_recharge_ms != 0 && now >= value.next_recharge_ms {
        let restored = 1 + (now - value.next_recharge_ms) / interval;
        value.balance = (u64::from(value.balance) + restored).min(u64::from(cap)) as u32;
        value.next_recharge_ms = if value.balance >= cap {
            0
        } else {
            value.next_recharge_ms.saturating_add(restored.saturating_mul(interval))
        };
    }
    Some(value)
}

pub(crate) fn blossom_resin_property(state: &BasicFeatureState, now: u64) -> Option<cn::PlayerProperty> {
    let profile = cn::profile_resources::loaded()?;
    let value = blossom_resin_at(state, profile.blossom_camps.as_ref()?, now)?;
    Some(cn::PlayerProperty {
        kind: cn::PROP_PLAYER_RESIN,
        integer: i64::from(value.balance),
        value: i64::from(value.balance),
    })
}

impl SavedBlossomResin {
    fn add(&mut self, amount: u32) -> Result<(), i32> {
        self.balance = self.balance.checked_add(amount).ok_or(661)?;
        let cap = cn::bootstrap_properties()[&cn::PROP_PLAYER_RESIN].value as u32;
        if self.balance >= cap {
            self.next_recharge_ms = 0;
        }
        Ok(())
    }

    fn spend(&mut self, amount: u32, now: u64, interval: u64) -> Result<(), i32> {
        self.balance = self.balance.checked_sub(amount).ok_or(660)?;
        let cap = cn::bootstrap_properties()[&cn::PROP_PLAYER_RESIN].value as u32;
        if self.next_recharge_ms == 0 && self.balance < cap {
            self.next_recharge_ms = now.saturating_add(interval.saturating_mul(1000));
        }
        Ok(())
    }

    fn buy(
        &mut self,
        rules: &cn::profile_resources::ResinExchangeResources,
        shops: &cn::profile_resources::ShopsResources,
        now: u64,
    ) -> Result<(u32, u32), i32> {
        let day = shops::recharge_day(shops, (now / 1000) as u32);
        if day != self.purchase_day {
            self.purchase_day = day;
            self.purchases = 0;
        }
        let price = *rules.purchase_prices.get(self.purchases as usize).ok_or(663)?;
        let hcoin = shops.currencies.get("hcoin").ok_or(803)?.item_id;
        if price == 0 || rules.purchase_amount == 0 {
            return Err(803);
        }
        self.add(rules.purchase_amount)?;
        self.purchases += 1;
        Ok((hcoin, price))
    }
}

pub(crate) fn blossom_resin_packets(state: &BasicFeatureState, now: u64) -> Vec<OutboundPacket> {
    let Some(profile) = cn::profile_resources::loaded() else {
        return Vec::new();
    };
    let Some(value) = profile
        .blossom_camps
        .as_ref()
        .and_then(|resources| blossom_resin_at(state, resources, now))
    else {
        return Vec::new();
    };
    resin_balance_packets(&value, profile.shops.as_ref(), now)
}

fn resin_balance_packets(
    value: &SavedBlossomResin,
    shop: Option<&cn::profile_resources::ShopsResources>,
    now: u64,
) -> Vec<OutboundPacket> {
    let buy_count = shop
        .filter(|shop| shops::recharge_day(shop, (now / 1000) as u32) == value.purchase_day)
        .map_or(0, |_| value.purchases);
    let resin = cn::PlayerProperty {
        kind: cn::PROP_PLAYER_RESIN,
        integer: i64::from(value.balance),
        value: i64::from(value.balance),
    };
    vec![
        OutboundPacket::encode(
            cn::PLAYER_PROPERTIES_NOTIFY,
            &cn::PlayerPropertiesNotify {
                properties: [(resin.kind, resin)].into(),
            },
        ),
        OutboundPacket::encode(
            bf::RESIN_CHANGE_NOTIFY,
            &bf::ResinChangeNotify {
                cur_buy_count: buy_count,
                cur_value: value.balance,
                next_add_timestamp: (value.next_recharge_ms / 1000) as u32,
            },
        ),
    ]
}

pub(crate) fn claim_blossom_rewards(
    state: &mut BasicFeatureState,
    resources: &cn::profile_resources::BlossomCampResources,
    idx: usize,
    uid: u32,
    now: u64,
    inventory: &BTreeMap<u64, cn::StoreItem>,
    mora_item_id: u32,
    payment: BlossomPayment,
    shop: Option<&cn::profile_resources::ShopsResources>,
    gameplay: Option<&cn::profile_resources::ExtendedGameplayResources>,
) -> Result<(Vec<ef::ItemHint>, Vec<cn::StoreItem>, Vec<OutboundPacket>), i32> {
    let camp = &state.active_blossoms[idx];
    if camp.state != BLOSSOM_SCHEDULE_REWARD || camp.resin == 0 || camp.reward_gadget_id == 0 {
        return Err(803);
    }
    let Some(totals) = resources
        .reward_previews
        .get(&camp.reward_id)
        .and_then(|items| roll_reward_preview(items))
    else {
        return Err(803);
    };
    claim_resin_reward(
        state,
        resources,
        camp.resin,
        totals,
        uid,
        now,
        inventory,
        mora_item_id,
        payment,
        shop,
        gameplay,
    )
}

#[derive(Debug, Clone)]
pub(crate) struct ActiveWorldBossChest {
    pub placement: cn::profile_resources::WorldBossChest,
    pub deadline: u64,
    pub rewards: Option<BTreeMap<u32, u32>>,
    pub source: u32,
    pub confirming: bool,
}

pub(crate) fn claim_resin_reward(
    state: &mut BasicFeatureState,
    resources: &cn::profile_resources::BlossomCampResources,
    resin_cost: u32,
    totals: BTreeMap<u32, u32>,
    uid: u32,
    now: u64,
    inventory: &BTreeMap<u64, cn::StoreItem>,
    mora_item_id: u32,
    payment: BlossomPayment,
    shop: Option<&cn::profile_resources::ShopsResources>,
    gameplay: Option<&cn::profile_resources::ExtendedGameplayResources>,
) -> Result<(Vec<ef::ItemHint>, Vec<cn::StoreItem>, Vec<OutboundPacket>), i32> {
    let mut resin = blossom_resin_at(state, resources, now).ok_or(803)?;
    let mut cost = None;
    let mut attendance_cost = 0;
    let multiplier = match payment {
        BlossomPayment::Resin(units) | BlossomPayment::Primogems(units) => {
            let spent = resin_cost.checked_mul(units).ok_or(830)?;
            if matches!(payment, BlossomPayment::Primogems(_)) {
                let rules = resources.resin_exchange.as_ref().ok_or(803)?;
                cost = Some(resin.buy(rules, shop.ok_or(803)?, now)?);
                attendance_cost = rules.purchase_amount;
            } else {
                attendance_cost = spent;
            }
            resin.spend(spent, now, resources.resin_recharge_seconds)?;
            units
        }
        BlossomPayment::Condensed => {
            let rules = resources.resin_exchange.as_ref().ok_or(803)?;
            if rules.condensed_resin_item == 0
                || rules.condensed_resin_value < resin_cost
                || rules.condensed_resin_value % resin_cost != 0
            {
                return Err(803);
            }
            cost = Some((rules.condensed_resin_item, 1));
            rules.condensed_resin_value / resin_cost
        }
    };
    let mut grants = Vec::new();
    let mut artifacts = Vec::new();
    let mut next_guid = state.next_crafted_guid;
    let mut rng = rand::rng();
    for (id, count) in totals {
        let count = count.checked_mul(multiplier).ok_or(617)?;
        if let Some(gameplay) = gameplay.filter(|gameplay| gameplay.reliquary_ranks.contains_key(&id)) {
            let output = gameplay.reliquary_drop_outputs.get(&id).ok_or(803)?;
            for _ in 0..count {
                while inventory.contains_key(&next_guid)
                    || state.crafted_reliquaries.contains_key(&next_guid)
                    || state.deleted_item_guids.contains(&next_guid)
                {
                    next_guid = next_guid.checked_add(1).ok_or(617)?;
                }
                artifacts.push(roll_reliquary(gameplay, output, next_guid, &mut rng).ok_or(803)?);
                next_guid = next_guid.checked_add(1).ok_or(617)?;
            }
            continue;
        }
        let virtual_only = id != mora_item_id && resources.virtual_reward_items.contains(&id);
        let limit = if virtual_only || id == mora_item_id {
            u32::MAX
        } else {
            astralia_protocol::resource::catalogs::items::profile_stack_limit(id).ok_or(803)?
        };
        let current = state
            .item_count_overrides
            .get(&id)
            .copied()
            .or_else(|| {
                inventory.values().find_map(|item| {
                    item.material
                        .as_ref()
                        .filter(|_| item.item_id == id)
                        .map(|material| material.count)
                })
            })
            .unwrap_or_default();
        if count > limit.saturating_sub(current) {
            return Err(617);
        }
        grants.push((id, count, limit, current, virtual_only));
    }
    let mut payment_packets = if let Some((id, count)) = cost {
        shops::apply_inventory(
            state,
            uid,
            inventory,
            shop.ok_or(803)?,
            [(id, count)].into(),
            &BTreeMap::new(),
        )
        .map_err(|_| {
            if matches!(payment, BlossomPayment::Primogems(_)) {
                624
            } else {
                609
            }
        })?
    } else {
        Vec::new()
    };
    let mut hints = Vec::new();
    let mut items = Vec::new();
    let pending_before = state.pending_material_grants.len();
    for (id, count, limit, current, virtual_only) in grants {
        if virtual_only {
            state.item_count_overrides.insert(id, current + count);
        } else if let Some(item) = grant_bag_material_with_limit(state, uid, inventory, id, count, limit) {
            items.push(item);
        }
        hints.push(ef::ItemHint {
            item_id: id,
            count,
            ..Default::default()
        });
    }
    state.pending_material_grants.truncate(pending_before);
    if !artifacts.is_empty() {
        state.next_crafted_guid = next_guid;
        state
            .crafted_reliquaries
            .extend(artifacts.iter().map(|item| (item.guid, item.clone())));
        hints.extend(artifacts.iter().map(|item| ef::ItemHint {
            item_id: item.item_id,
            count: 1,
            ..Default::default()
        }));
        items.extend(artifacts);
    }
    state.blossom_resin = Some(resin);
    if let Some(gameplay) = gameplay {
        payment_packets.extend(state.attendance_after_resin_spent(gameplay, now, attendance_cost));
    }
    Ok((hints, items, payment_packets))
}

#[derive(Clone, Copy)]
pub(crate) enum BlossomPayment {
    Resin(u32),
    Primogems(u32),
    Condensed,
}

impl BlossomPayment {
    pub(crate) fn from_request(request: &bf::GadgetInteractReq) -> Result<Self, i32> {
        if request.resin_cost_type == bf::ResinCostType::Condense as i32 {
            return Ok(Self::Condensed);
        }
        let units = match request.config_id {
            0 | 1 => 1,
            2 => 2,
            _ => return Err(830),
        };
        match request.resin_cost_type {
            code if code == bf::ResinCostType::None as i32 || code == bf::ResinCostType::Normal as i32 => {
                Ok(Self::Resin(units))
            }
            code if code == bf::ResinCostType::Hcoin as i32 => Ok(Self::Primogems(units)),
            _ => Err(830),
        }
    }
}

fn refill_blossom_resin(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    profile: &cn::profile_resources::LoadedProtocolResources,
    item: Option<(u32, u32)>,
) -> Result<Vec<OutboundPacket>, i32> {
    let resources = profile.blossom_camps.as_ref().ok_or(803)?;
    let rules = resources.resin_exchange.as_ref().ok_or(803)?;
    let shop = profile.shops.as_ref().ok_or(803)?;
    let mut resin = blossom_resin_at(state, resources, ctx.now_ms).ok_or(803)?;
    let (id, cost, restored, reason) = match item {
        None => {
            let (id, price) = resin.buy(rules, shop, ctx.now_ms)?;
            (id, price, rules.purchase_amount, rules.purchase_reason)
        }
        Some((id, quantity)) => {
            let refill = rules.refill_items.get(&id).ok_or(604)?;
            if quantity == 0 || quantity > refill.max_use_count {
                return Err(609);
            }
            let added = refill
                .amount
                .checked_mul(quantity)
                .filter(|&count| count != 0)
                .ok_or(661)?;
            resin.add(added)?;
            (id, quantity, added, rules.item_use_reason)
        }
    };
    if rules.original_resin_item == 0 || reason == 0 {
        return Err(803);
    }
    let mut out = shops::apply_inventory(
        state,
        ctx.uid,
        ctx.inventory,
        shop,
        [(id, cost)].into(),
        &BTreeMap::new(),
    )
    .map_err(|_| if item.is_some() { 609 } else { 624 })?;
    out.extend(resin_balance_packets(&resin, Some(shop), ctx.now_ms));
    out.push(OutboundPacket::encode(
        ef::ITEM_ADD_HINT_NOTIFY,
        &ef::ItemAddHintNotify {
            reason,
            item_list: vec![ef::ItemHint {
                item_id: rules.original_resin_item,
                count: restored,
                ..Default::default()
            }],
            ..Default::default()
        },
    ));
    state.blossom_resin = Some(resin);
    Ok(out)
}

pub(crate) fn scene_enter_sync_packets(
    state: &mut BasicFeatureState,
    synthesis_unlock_supported: bool,
    client_multi_list_supported: bool,
) -> Vec<OutboundPacket> {
    let mut out = Vec::new();
    if client_multi_list_supported && !state.sent_client_multi_list {
        out.push(OutboundPacket::encode(
            bf::CLIENT_MULTI_LIST_NOTIFY,
            &bf::ClientMultiListNotify::default(),
        ));
        state.sent_client_multi_list = true;
    }
    let Some(res) = cn::profile_resources::loaded() else {
        return out;
    };
    if let Some(inv) = &res.investigations {
        out.extend(investigation_snapshots(state, inv));
    }
    if !state.sent_synthesis_unlocks {
        let unlocks = synthesis_unlock_packets(res.combines.values());
        if synthesis_unlock_supported {
            out.extend(unlocks);
        } else if !unlocks.is_empty() {
        }
        state.sent_synthesis_unlocks = true;
    }
    if !res.offering_quest_global_vars.is_empty()
        || res
            .snezhnaya_content
            .as_ref()
            .is_some_and(|s| !s.train_unlock_vars.is_empty() || !s.train_clear_vars.is_empty())
        || res
            .all_quests
            .as_ref()
            .is_some_and(|quests| !quests.traveler_resonance_quest_globals.is_empty())
    {
        let mut vars: BTreeMap<u32, i32> = res.offering_quest_global_vars.iter().copied().collect();
        if let Some(snez) = &res.snezhnaya_content {
            vars.extend(snez.train_clear_vars.iter().map(|&id| (id, 0)));
            for &v in &snez.train_unlock_vars {
                if v > 0 {
                    vars.entry(v).or_insert(1);
                }
            }
        }
        if let Some(quests) = &res.all_quests {
            vars.extend(quests.traveler_resonance_quest_globals.iter().copied());
        }
        let var_list: Vec<cn::quests::QuestGlobalVar> = vars
            .into_iter()
            .map(|(key, value)| cn::quests::QuestGlobalVar { key, value })
            .collect();
        out.push(OutboundPacket::encode(
            cn::quests::QUEST_GLOBAL_VAR_NOTIFY,
            &cn::quests::QuestGlobalVarNotify { var_list },
        ));
    }
    if let Some(snez) = &res.snezhnaya_content {
        if !snez.train_stations.is_empty() {
            out.push(OutboundPacket::encode(
                ef::SNEZHNAYA_TRAIN_STATE_NOTIFY,
                &ef::SnezhnayaTrainStateNotify {
                    reached_station_list: snez.train_stations.clone(),
                    state: 0,
                    ..Default::default()
                },
            ));
        }
    }
    if !res.compound_ids.is_empty() || !state.compound_queues.is_empty() {
        out.push(OutboundPacket::encode(
            bf::COMPOUND_DATA_NOTIFY,
            &bf::CompoundDataNotify {
                unlock_compound_list: res.compound_ids.clone(),
                compound_que_data_list: state.compound_queues.clone(),
            },
        ));
    }
    if let Some(recipes) = &res.recipes
        && !recipes.forge_ids.is_empty()
    {
        out.push(forge_snapshot(state, recipes));
    }
    if let Some(legends) = &res.local_legends
        && (!legends.groups.is_empty() || !legends.legends.is_empty())
    {
        out.push(gallant_path_snapshot(legends));
    }
    if let Some(ext) = &res.extended_gameplay {
        if !ext.personal_lines.is_empty() {
            out.push(OutboundPacket::encode(
                ef::PERSONAL_LINE_ALL_DATA_RSP,
                &build_personal_line_all_data(ext),
            ));
        }
        if !ext.coop_chapters.is_empty() || !ext.coop_chapters_full.is_empty() {
            out.push(OutboundPacket::encode(
                ef::COOP_DATA_NOTIFY,
                &build_coop_data_notify(ext),
            ));
        }
        if !ext.quest_event_archives.is_empty() {
            out.push(OutboundPacket::encode(
                ef::QUEST_EVENT_ARCHIVE_INFO_UPDATE_NOTIFY,
                &build_quest_event_archive_notify(ext),
            ));
        }
    }
    out
}

#[derive(Clone, Copy)]
enum CityRewardKind {
    Level,
    Exploration,
    Quest,
}

fn profile_reputation_city(city_id: u32) -> Option<cn::profile_resources::ReputationCityEntry> {
    cn::profile_resources::loaded()?
        .reputation
        .as_ref()?
        .cities
        .iter()
        .find(|entry| entry.city_id == city_id)
        .cloned()
}

fn claim_city_rewards(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    city_id: u32,
    kind: CityRewardKind,
    ids: &[u32],
) -> Option<(Vec<bf::ItemParam>, Vec<OutboundPacket>)> {
    let profile = cn::profile_resources::loaded()?;
    let city = profile
        .reputation
        .as_ref()?
        .cities
        .iter()
        .find(|city| city.city_id == city_id)?;
    let (available, claimed) = match kind {
        CityRewardKind::Level => (&city.level_rewards, &state.taken_reputation_levels),
        CityRewardKind::Exploration => (&city.explore_rewards, &state.taken_reputation_explores),
        CityRewardKind::Quest => (&city.quest_rewards, &state.taken_reputation_quests),
    };
    if ids.is_empty() || ids.len() > available.len() {
        return None;
    }
    let mut totals = BTreeMap::<u32, u32>::new();
    let mut unique = BTreeSet::new();
    for &id in ids {
        if claimed.get(&city_id).is_some_and(|claimed| claimed.contains(&id)) || !unique.insert(id) {
            return None;
        }
        for &[item, count] in available.get(&id)? {
            let total = totals.entry(item).or_default();
            *total = total.checked_add(count)?;
        }
    }
    let mut caps = BTreeMap::new();
    for (&item, &count) in &totals {
        let cap = if item == city.virtual_item_id || item == profile.mora_item_id {
            u32::MAX
        } else {
            let cap = astralia_protocol::resource::catalogs::items::profile_stack_limit(item);

            cap?
        };
        let current = state
            .item_count_overrides
            .get(&item)
            .copied()
            .or_else(|| {
                ctx.inventory
                    .values()
                    .find_map(|entry| (entry.item_id == item).then_some(entry.material.as_ref()?.count))
            })
            .unwrap_or_default();
        if count > cap.saturating_sub(current) {
            return None;
        }
        caps.insert(item, (current, cap));
    }
    let mut items = Vec::new();
    let mut store = Vec::new();
    for (item_id, count) in totals {
        let (current, cap) = caps[&item_id];
        if item_id == city.virtual_item_id {
            state.item_count_overrides.insert(item_id, current + count);
        } else if let Some(item) =
            grant_bag_material_with_limit(state, ctx.uid, ctx.inventory, item_id, count, cap)
        {
            store.push(item);
        }
        items.push(bf::ItemParam { item_id, count });
    }
    let claimed = match kind {
        CityRewardKind::Level => &mut state.taken_reputation_levels,
        CityRewardKind::Exploration => &mut state.taken_reputation_explores,
        CityRewardKind::Quest => &mut state.taken_reputation_quests,
    };
    claimed.entry(city_id).or_default().extend(unique);
    let mut out = Vec::new();
    if !store.is_empty() {
        out.push(OutboundPacket::encode(
            cn::STORE_CHANGE_NOTIFY,
            &cn::StoreChange { store: 1, items: store },
        ));
    }
    Some((items, out))
}

fn city_reputation_packet(
    state: &BasicFeatureState,
    city: Option<&cn::profile_resources::ReputationCityEntry>,
    city_id: u32,
    now_ms: u64,
) -> OutboundPacket {
    let Some(city) = city else {
        return OutboundPacket::encode(
            bf::GET_CITY_REPUTATION_INFO_RSP,
            &bf::GetCityReputationInfoRsp {
                city_id,
                retcode: 1,
                city_reputation_info: None,
            },
        );
    };
    let level = city.max_level;
    let taken_levels = state.taken_reputation_levels.get(&city_id).map_or_else(
        || {
            if city.level_rewards.is_empty() {
                (1..=level).collect()
            } else {
                Vec::new()
            }
        },
        |levels| levels.iter().copied().collect(),
    );
    let taken_explores = state.taken_reputation_explores.get(&city_id).map_or_else(
        || {
            if city.explore_rewards.is_empty() {
                city.explore_ids.clone()
            } else {
                Vec::new()
            }
        },
        |explores| explores.iter().copied().collect(),
    );
    let finished_quests = city.parent_quest_ids.clone();
    let taken_quests = state.taken_reputation_quests.get(&city_id).map_or_else(
        || {
            if city.quest_rewards.is_empty() {
                finished_quests.clone()
            } else {
                Vec::new()
            }
        },
        |quests| quests.iter().copied().collect(),
    );
    let request_info_list = city
        .requests
        .iter()
        .map(|request| bf::ReputationRequestInfo {
            request_id: request.request_id,
            quest_id: request.quest_id,
            is_taken_reward: false,
        })
        .collect();
    OutboundPacket::encode(
        bf::GET_CITY_REPUTATION_INFO_RSP,
        &bf::GetCityReputationInfoRsp {
            city_id,
            retcode: 0,
            city_reputation_info: Some(bf::CityReputationInfo {
                taken_level_reward_list: taken_levels,
                extra_level_reward_list: Vec::new(),
                extra_accept_request_num: 0,
                total_accept_request_num: 3,
                quest_info: Some(bf::CityReputationQuestInfo {
                    is_open: true,
                    finished_parent_quest_list: finished_quests,
                    taken_parent_quest_reward_list: taken_quests,
                }),
                level,
                exp: state
                    .item_count_overrides
                    .get(&city.virtual_item_id)
                    .copied()
                    .unwrap_or_default(),
                explore_info: Some(bf::CityReputationExploreInfo {
                    is_open: true,
                    taken_explore_reward_list: taken_explores,
                    explore_percent: 100,
                }),
                hunt_info: Some(bf::CityReputationHuntInfo {
                    cur_week_finish_num: 0,
                    has_reward: false,
                    is_open: true,
                }),
                request_info: Some(bf::CityReputationRequestInfo {
                    request_info_list,
                    is_open: true,
                }),
                next_refresh_time: ((now_ms / 1000) as u32).saturating_add(7 * 86_400),
            }),
        },
    )
}

fn gcg_deck_valid(resources: &cn::profile_resources::GcgDeckResources, characters: &[u32], cards: &[u32]) -> bool {
    if resources.starter_characters.is_empty()
        || resources.starter_cards.is_empty()
        || characters.len() != resources.starter_characters.len()
        || cards.len() != resources.starter_cards.len()
        || !characters.iter().all(|id| resources.character_ids.contains(id))
        || characters.iter().copied().collect::<BTreeSet<_>>().len() != characters.len()
    {
        return false;
    }
    let mut copies = BTreeMap::<u32, u32>::new();
    cards.iter().all(|id| {
        let count = copies.entry(*id).or_default();
        *count += 1;
        *count <= 2 && resources.collectible_ids.contains(id) && !resources.character_ids.contains(id)
    })
}

fn gcg_deck_snapshot(
    state: &BasicFeatureState,
    resources: &cn::profile_resources::GcgDeckResources,
) -> bf::GCGDSDataNotify {
    let first_slot = resources.slot_ids.first().copied().unwrap_or(0);
    let mut decks = Vec::new();
    for &id in &resources.slot_ids {
        let deck = state.gcg_decks.get(&id).cloned().or_else(|| {
            (id == first_slot && !resources.starter_cards.is_empty()).then(|| bf::GCGDSDeckData {
                id,
                is_valid: true,
                character_card_list: resources.starter_characters.clone(),
                card_list: resources.starter_cards.clone(),
                ..Default::default()
            })
        });
        if let Some(mut deck) = deck {
            if let Some(name) = state.gcg_deck_names.get(&id) {
                deck.name.clone_from(name);
            }
            deck.is_valid = gcg_deck_valid(resources, &deck.character_card_list, &deck.card_list);
            if !resources.card_back_ids.contains(&deck.card_back_id) {
                deck.card_back_id = 0;
            }
            if !resources.field_ids.contains(&deck.field_id) {
                deck.field_id = 0;
            }
            decks.push(deck);
        }
    }
    bf::GCGDSDataNotify {
        cur_deck_id: decks.iter().find(|deck| deck.is_valid).map_or(0, |deck| deck.id),
        card_list: resources
            .collectible_ids
            .iter()
            .map(|&card_id| bf::GCGDSCardData {
                card_id,
                num: if resources.character_ids.contains(&card_id) {
                    1
                } else {
                    2
                },
                unlocked_face_types: resources
                    .card_faces
                    .get(&card_id)
                    .into_iter()
                    .flatten()
                    .copied()
                    .collect(),
                proficiency_rewards_taken: resources
                    .proficiency_reward_indices
                    .get(&card_id)
                    .into_iter()
                    .flatten()
                    .copied()
                    .collect(),
                proficiency: resources.max_proficiency.get(&card_id).copied().unwrap_or_default(),
                face_type: state
                    .gcg_card_faces
                    .get(&card_id)
                    .copied()
                    .filter(|face| {
                        resources
                            .card_faces
                            .get(&card_id)
                            .is_some_and(|faces| faces.contains(face))
                    })
                    .unwrap_or_default(),
            })
            .collect(),
        unlocked_card_back_ids: resources.card_back_ids.iter().copied().collect(),
        deck_list: decks,
        unlocked_deck_ids: resources.slot_ids.iter().copied().collect(),
        unlocked_field_ids: resources.field_ids.iter().copied().collect(),
    }
}

fn set_gcg_deck_design(
    state: &mut BasicFeatureState,
    resources: &cn::profile_resources::GcgDeckResources,
    deck_id: u32,
    all_decks: bool,
    design_id: u32,
    is_back: bool,
) -> bool {
    let designs = if is_back {
        &resources.card_back_ids
    } else {
        &resources.field_ids
    };
    if (!all_decks && !resources.slot_ids.contains(&deck_id)) || (design_id != 0 && !designs.contains(&design_id))
    {
        return false;
    }
    for mut deck in gcg_deck_snapshot(state, resources).deck_list {
        if all_decks || deck.id == deck_id {
            if is_back {
                deck.card_back_id = design_id;
            } else {
                deck.field_id = design_id;
            }
            state.gcg_decks.insert(deck.id, deck);
        }
    }
    all_decks || state.gcg_decks.contains_key(&deck_id)
}

fn gcg_growth_snapshot(resources: &cn::profile_resources::GcgDeckResources) -> Vec<OutboundPacket> {
    let Some(&level) = resources.growth_levels.last() else {
        return Vec::new();
    };
    vec![
        OutboundPacket::encode(
            ef::GCG_BASIC_DATA_NOTIFY,
            &ef::GcgBasicDataNotify {
                exp: 0,
                level,
                level_reward_taken_list: resources.levels_with_rewards.iter().copied().collect(),
            },
        ),
        OutboundPacket::encode(ef::GCG_GROWTH_LEVEL_NOTIFY, &ef::GcgGrowthLevelNotify { exp: 0, level }),
    ]
}

const DAILY_TASK_DAY_MS: u64 = 86_400_000;

pub(crate) fn daily_task_day(now_ms: u64) -> u64 {
    cn::profile_resources::loaded()
        .as_ref()
        .and_then(|profile| profile.shops.as_ref())
        .map_or(now_ms / DAILY_TASK_DAY_MS, |shops| {
            shops::recharge_day(shops, (now_ms / 1000) as u32) as u64
        })
}

pub(crate) fn weekly_boss_period(now_ms: u64) -> u64 {
    daily_task_day(now_ms).saturating_add(3) / 7
}

fn daily_reward_tier(
    resources: &cn::profile_resources::ExtendedGameplayResources,
) -> Option<&cn::profile_resources::DailyRewardTier> {
    let level = astralia_protocol::values::SANDBOX_PLAYER_LEVEL;
    resources
        .daily_rewards
        .iter()
        .find(|tier| (tier.min_player_level..=tier.max_player_level).contains(&level))
}

pub(crate) fn daily_score_reward_id(resources: &cn::profile_resources::ExtendedGameplayResources) -> u32 {
    daily_reward_tier(resources).map_or(0, |tier| tier.score_preview)
}

impl BasicFeatureState {
    fn attendance_after_resin_spent(
        &mut self,
        resources: &cn::profile_resources::ExtendedGameplayResources,
        now_ms: u64,
        amount: u32,
    ) -> Option<OutboundPacket> {
        let notice = self.spend_resin_for_attendance(resources, now_ms, amount)?;
        Some(OutboundPacket::encode(ef::DAILY_ATTENDANCE_DATA_NOTIFY, &notice))
    }

    fn ensure_daily_attendance(&mut self, day: u64) -> &mut SavedDailyAttendance {
        let long_term = self.daily_attendance.as_ref().map_or(0, |att| att.long_term_points);
        if self.daily_attendance.as_ref().is_none_or(|att| att.day != day) {
            self.daily_attendance = Some(SavedDailyAttendance {
                day,
                long_term_points: long_term,
                ..Default::default()
            });
        }
        self.daily_attendance.get_or_insert(SavedDailyAttendance {
            day,
            long_term_points: long_term,
            ..Default::default()
        })
    }

    fn reset_daily_attendance_on_login(&mut self, now_ms: u64) {
        let attendance = self.ensure_daily_attendance(daily_task_day(now_ms));
        attendance.cur_progress = 0;
        attendance.claimed_slots = 0;
        attendance.resin_remainder = 0;
    }

    pub(crate) fn roll_daily_attendance(
        &mut self,
        resources: &cn::profile_resources::ExtendedGameplayResources,
        uid: u32,
        now: u64,
    ) -> Vec<OutboundPacket> {
        let day = daily_task_day(now);
        let attendance_current = self.daily_attendance.as_ref().is_some_and(|att| att.day == day);
        let board_current = self.daily_task_board.as_ref().is_none_or(|board| board.day == day);
        if resources.daily_attendance.is_none() || (attendance_current && board_current) {
            return Vec::new();
        }
        self.ensure_daily_attendance(day);
        let mut packets = Vec::new();
        if let Some(board) = self.select_daily_task_city(resources, self.daily_task_filter_city, uid, now) {
            packets.push(OutboundPacket::encode(ef::WORLD_OWNER_DAILY_TASK_NOTIFY, &board));
        }
        packets.push(OutboundPacket::encode(
            ef::DAILY_TASK_DATA_NOTIFY,
            &self.daily_task_data_notify(resources, uid, now),
        ));
        packets.push(OutboundPacket::encode(
            ef::DAILY_ATTENDANCE_DATA_NOTIFY,
            &self.daily_attendance_notify(resources, now),
        ));
        packets
    }

    pub(crate) fn add_daily_attendance_points(
        &mut self,
        resources: &cn::profile_resources::ExtendedGameplayResources,
        now_ms: u64,
        points: u32,
    ) -> Option<ef::DailyAttendanceDataNotify> {
        let rules = resources.daily_attendance.as_ref()?;
        let day = daily_task_day(now_ms);
        let room = rules
            .max_points()
            .saturating_sub(self.commission_reward_progress(day, rules));
        let att = self.ensure_daily_attendance(day);
        let earned_today = points.min(room);
        att.cur_progress += earned_today;
        att.long_term_points = att.long_term_points.saturating_add(points - earned_today);
        Some(self.daily_attendance_notify(resources, now_ms))
    }

    pub(crate) fn spend_resin_for_attendance(
        &mut self,
        resources: &cn::profile_resources::ExtendedGameplayResources,
        now_ms: u64,
        resin_spent: u32,
    ) -> Option<ef::DailyAttendanceDataNotify> {
        let rules = resources.daily_attendance.as_ref()?;
        if resin_spent == 0 || rules.resin_per_slot == 0 {
            return None;
        }
        let day = daily_task_day(now_ms);
        let room = rules
            .max_points()
            .saturating_sub(self.commission_reward_progress(day, rules));
        let att = self.ensure_daily_attendance(day);
        if room == 0 || att.long_term_points == 0 {
            return None;
        }
        let rate = u64::from(rules.resin_per_slot);
        let points = u64::from(resin_spent) * u64::from(rules.points_per_slot) + u64::from(att.resin_remainder);
        att.resin_remainder = (points % rate) as u32;
        let convertible = (points / rate).min(u64::from(u32::MAX)) as u32;
        let convertible = convertible.min(att.long_term_points).min(room);
        if convertible == 0 {
            return None;
        }
        att.long_term_points -= convertible;
        att.cur_progress += convertible;
        Some(self.daily_attendance_notify(resources, now_ms))
    }

    pub(crate) fn finished_daily_count(&self, day: u64) -> u32 {
        let board_done = self
            .daily_task_board
            .as_ref()
            .filter(|board| board.day == day)
            .map_or(0, |board| {
                board.tasks.iter().filter(|task| task.is_finished).count() as u32
            });
        let att_claimed = self
            .daily_attendance
            .as_ref()
            .filter(|att| att.day == day)
            .map_or(0, |att| att.claimed_slots);
        self.daily_paid_tasks
            .as_ref()
            .filter(|paid| paid.day == day)
            .map_or(board_done.max(att_claimed), |paid| {
                (paid.tasks.len() as u32).saturating_add(att_claimed)
            })
    }

    fn commission_reward_progress(&self, day: u64, rules: &cn::profile_resources::DailyAttendanceRules) -> u32 {
        let attendance = self.daily_attendance.as_ref().filter(|att| att.day == day);
        let points = attendance.map_or(0, |att| att.cur_progress);
        let claimed = attendance.map_or(0, |att| att.claimed_slots);
        points.saturating_add(
            self.finished_daily_count(day)
                .saturating_sub(claimed)
                .saturating_mul(rules.points_per_slot),
        )
    }

    fn ensure_daily_paid_tasks(&mut self, day: u64, previous: Option<&SavedDailyTaskBoard>) {
        if self.daily_paid_tasks.as_ref().is_some_and(|paid| paid.day == day) {
            return;
        }
        let tasks = previous
            .filter(|board| board.day == day)
            .into_iter()
            .flat_map(|board| &board.tasks)
            .filter(|task| task.is_finished)
            .map(|task| task.daily_task_id)
            .collect();
        let deferred = self.daily_paid_tasks.take().map_or_else(Vec::new, |previous| {
            let mut deferred = previous.deferred;
            deferred.extend(previous.pending);
            deferred
        });
        self.daily_paid_tasks = Some(SavedDailyPaidTasks {
            day,
            tasks,
            deferred,
            ..Default::default()
        });
    }

    pub(crate) fn daily_task_data_notify(
        &self,
        resources: &cn::profile_resources::ExtendedGameplayResources,
        uid: u32,
        now_ms: u64,
    ) -> ef::DailyTaskDataNotify {
        let day = daily_task_day(now_ms);
        let finished_num = self.finished_daily_count(day);
        ef::DailyTaskDataNotify {
            finished_uid_daily_task_list: if finished_num > 0 {
                vec![bf::Uint32Pair {
                    key: uid,
                    value: finished_num,
                }]
            } else {
                Vec::new()
            },
            score_reward_id: daily_score_reward_id(resources),
            is_taken_score_reward: self.daily_score_claim_day == Some(day),
            finished_num,
        }
    }

    pub(crate) fn daily_attendance_notify(
        &self,
        resources: &cn::profile_resources::ExtendedGameplayResources,
        now_ms: u64,
    ) -> ef::DailyAttendanceDataNotify {
        let day = daily_task_day(now_ms);
        let att = self.daily_attendance.as_ref().filter(|a| a.day == day);
        let cur_progress = att.map_or(0, |a| a.cur_progress);
        let claimed_slots = att.map_or(0, |a| a.claimed_slots);
        let long_term = self.daily_attendance.as_ref().map_or(0, |a| a.long_term_points);
        let reward_preview_id = daily_reward_tier(resources)
            .and_then(|tier| tier.task_previews.values().next().copied())
            .unwrap_or_default();
        let offset_seconds = cn::profile_resources::loaded()
            .as_ref()
            .and_then(|p| p.shops.as_ref())
            .map_or(0, |shops| {
                (i64::from(shops.utc_offset_hours) - i64::from(shops.reset_hour)) * 3600
            });
        let next_reset_s = ((day as i64 + 1) * (DAILY_TASK_DAY_MS / 1000) as i64 - offset_seconds) as u32;
        let max_progress = resources
            .daily_attendance
            .as_ref()
            .map_or(0, |rules| rules.max_points());
        ef::DailyAttendanceDataNotify {
            reward_preview_id,
            cur_progress,
            daily_entry_id: claimed_slots,
            max_progress,
            daily_group_id: long_term,
            time_stamp: next_reset_s,
            daily_config_id: 1,
        }
    }
}

fn claim_daily_attendance_reward(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    resources: &cn::profile_resources::ExtendedGameplayResources,
) -> Option<(u32, Vec<bf::ItemParam>, Vec<cn::StoreItem>)> {
    let rules = resources.daily_attendance.as_ref()?;
    let day = daily_task_day(ctx.now_ms);
    let finished_before = state.finished_daily_count(day);
    if finished_before >= rules.slots {
        return None;
    }
    let att = state.ensure_daily_attendance(day);
    let earned_slots = att.cur_progress.checked_div(rules.points_per_slot)?.min(rules.slots);
    let claimed_slots = att.claimed_slots;
    if earned_slots <= claimed_slots {
        return None;
    }
    let reserved = state
        .daily_paid_tasks
        .as_ref()
        .filter(|paid| paid.day == day)
        .map_or(0, |paid| paid.pending.len() as u32);
    let slots_to_claim =
        (earned_slots - claimed_slots).min(rules.slots.saturating_sub(finished_before.saturating_add(reserved)));
    if slots_to_claim == 0 {
        return None;
    }
    let tier = daily_reward_tier(resources)?;
    let preview_id = tier.task_previews.values().next().copied()?;
    let mut all_store = BTreeMap::new();
    let mut params_by_id = BTreeMap::<u32, u32>::new();
    for _ in 0..slots_to_claim {
        let Some((params, store)) = grant_daily_preview(state, ctx.uid, ctx.inventory, resources, preview_id)
        else {
            break;
        };
        for item in params {
            let count = params_by_id.entry(item.item_id).or_default();
            *count = count.saturating_add(item.count);
        }
        for item in store {
            all_store.insert(item.guid, item);
        }
        state.ensure_daily_attendance(day).claimed_slots += 1;
    }
    if params_by_id.is_empty() {
        return None;
    }
    let all_params = params_by_id
        .into_iter()
        .map(|(item_id, count)| bf::ItemParam { item_id, count })
        .collect();
    Some((preview_id, all_params, all_store.into_values().collect()))
}

fn claim_daily_score_reward(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    resources: &cn::profile_resources::ExtendedGameplayResources,
) -> Option<(Vec<bf::ItemParam>, Vec<cn::StoreItem>)> {
    let day = daily_task_day(ctx.now_ms);
    let slots = resources.daily_attendance.as_ref()?.slots;
    if state.daily_score_claim_day == Some(day) || state.finished_daily_count(day) < slots {
        return None;
    }
    let tier = daily_reward_tier(resources)?;
    let reward = grant_daily_preview(state, ctx.uid, ctx.inventory, resources, tier.score_preview)?;
    state.daily_score_claim_day = Some(day);
    Some(reward)
}

#[derive(Default)]
struct DailyClaim {
    packets: Vec<OutboundPacket>,
    items: Vec<bf::ItemParam>,
    attendance_preview: u32,
}

fn claim_daily_rewards(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    resources: &cn::profile_resources::ExtendedGameplayResources,
    attendance: bool,
    score: bool,
) -> DailyClaim {
    let day = daily_task_day(ctx.now_ms);
    if state.daily_paid_tasks.as_ref().is_none_or(|paid| paid.day != day) {
        let previous = state.daily_task_board.clone();
        state.ensure_daily_paid_tasks(day, previous.as_ref());
    }
    let before = state.finished_daily_count(day);
    let pending_start = state.pending_material_grants.len();
    let mut store: BTreeMap<_, _> = retry_daily_task_rewards(state, day, ctx.uid, ctx.inventory, resources)
        .into_iter()
        .map(|item| (item.guid, item))
        .collect();
    let task_rewards = state.pending_material_grants[pending_start..]
        .iter()
        .map(|&(item_id, count)| bf::ItemParam { item_id, count })
        .collect();
    let mut grants = vec![(27, task_rewards)];
    let mut claim = DailyClaim::default();
    if attendance && let Some((preview, params, items)) = claim_daily_attendance_reward(state, ctx, resources) {
        claim.attendance_preview = preview;
        grants.push((116, params));
        store.extend(items.into_iter().map(|item| (item.guid, item)));
    }
    if score && let Some((params, items)) = claim_daily_score_reward(state, ctx, resources) {
        grants.push((26, params));
        store.extend(items.into_iter().map(|item| (item.guid, item)));
    }
    let mut totals = BTreeMap::<u32, u32>::new();
    for (_, items) in grants.iter().skip(1) {
        for item in items {
            let total = totals.entry(item.item_id).or_default();
            *total = total.saturating_add(item.count);
        }
    }
    claim.items = totals
        .into_iter()
        .map(|(item_id, count)| bf::ItemParam { item_id, count })
        .collect();
    append_daily_reward_items(&mut claim.packets, &grants, store);
    append_daily_reward_update(&mut claim.packets, before, state, ctx, resources);
    claim
}

fn roll_reward_preview(items: &[cn::profile_resources::DailyRewardItem]) -> Option<BTreeMap<u32, u32>> {
    let mut totals = BTreeMap::<u32, u32>::new();
    let mut rng = rand::rng();
    for item in items {
        if item.id == 0 && item.count.is_empty() {
            continue;
        }
        let count = if let Some((lower, upper)) = item.count.split_once(';') {
            let lower: u32 = lower.parse().ok()?;
            let upper: u32 = upper.parse().ok()?;
            if lower > upper {
                return None;
            }
            rng.random_range(lower..=upper)
        } else {
            item.count.parse::<u32>().ok()?
        };
        if count != 0 {
            let total = totals.entry(item.id).or_default();
            *total = total.checked_add(count)?;
        }
    }
    if totals.is_empty() || totals.contains_key(&0) {
        return None;
    }
    Some(totals)
}

fn grant_daily_preview(
    state: &mut BasicFeatureState,
    uid: u32,
    inventory: &BTreeMap<u64, cn::StoreItem>,
    resources: &cn::profile_resources::ExtendedGameplayResources,
    preview: u32,
) -> Option<(Vec<bf::ItemParam>, Vec<cn::StoreItem>)> {
    let totals = resources
        .daily_reward_previews
        .get(&preview)
        .and_then(|items| roll_reward_preview(items));
    let Some(totals) = totals else {
        return None;
    };
    grant_reward_totals(state, uid, inventory, preview, totals)
}

fn grant_reward_totals(
    state: &mut BasicFeatureState,
    uid: u32,
    inventory: &BTreeMap<u64, cn::StoreItem>,
    _preview: u32,
    totals: BTreeMap<u32, u32>,
) -> Option<(Vec<bf::ItemParam>, Vec<cn::StoreItem>)> {
    let mut grants = Vec::new();
    let limits = astralia_protocol::resource::catalogs::items::stack_limits();
    for (id, count) in totals {
        let Ok(index) = limits.binary_search_by_key(&id, |row| row.0) else {
            return None;
        };
        let limit = match limits[index].1 {
            0 => u32::MAX,
            limit => limit,
        };
        let current = state
            .item_count_overrides
            .get(&id)
            .copied()
            .or_else(|| {
                inventory.values().find_map(|item| {
                    item.material
                        .as_ref()
                        .filter(|_| item.item_id == id)
                        .map(|value| value.count)
                })
            })
            .unwrap_or_default();
        if count > limit.saturating_sub(current) {
            return None;
        }
        grants.push((id, count, limit));
    }
    let mut params = Vec::new();
    let mut store = Vec::new();
    for (id, count, limit) in grants {
        store.push(grant_bag_material_with_limit(state, uid, inventory, id, count, limit)?);
        params.push(bf::ItemParam { item_id: id, count });
    }
    Some((params, store))
}

pub(crate) fn grant_completed_daily_tasks(
    state: &mut BasicFeatureState,
    previous: &SavedBasicFeatures,
    current: &ef::WorldOwnerDailyTaskNotify,
    uid: u32,
    inventory: &BTreeMap<u64, cn::StoreItem>,
    resources: &cn::profile_resources::ExtendedGameplayResources,
) -> Vec<cn::StoreItem> {
    let Some(day) = state.daily_task_board.as_ref().map(|board| board.day) else {
        return Vec::new();
    };
    let old = previous
        .player_options
        .as_ref()
        .and_then(|options| options.daily_task_board.as_ref());
    state.ensure_daily_paid_tasks(day, old);
    if let Some(paid) = state.daily_paid_tasks.as_mut() {
        for task in &current.task_list {
            if task.is_finished
                && !old.is_some_and(|board| {
                    board
                        .tasks
                        .iter()
                        .any(|previous| previous.daily_task_id == task.daily_task_id && previous.is_finished)
                })
                && resources.daily_attendance.as_ref().is_some_and(|rules| {
                    let claimed = state
                        .daily_attendance
                        .as_ref()
                        .filter(|att| att.day == day)
                        .map_or(0, |att| att.claimed_slots as usize);
                    paid.tasks.len() + paid.pending.len() + claimed < rules.slots as usize
                })
                && !paid.tasks.contains(&task.daily_task_id)
                && !paid.pending.contains(&task.daily_task_id)
            {
                paid.pending.push(task.daily_task_id);
            }
        }
    }
    retry_daily_task_rewards(state, day, uid, inventory, resources)
}

fn retry_daily_task_rewards(
    state: &mut BasicFeatureState,
    day: u64,
    uid: u32,
    inventory: &BTreeMap<u64, cn::StoreItem>,
    resources: &cn::profile_resources::ExtendedGameplayResources,
) -> Vec<cn::StoreItem> {
    let Some(paid) = state.daily_paid_tasks.as_ref().filter(|paid| paid.day == day) else {
        return Vec::new();
    };
    let pending: Vec<_> = paid
        .deferred
        .iter()
        .map(|&task| (task, false))
        .chain(paid.pending.iter().map(|&task| (task, true)))
        .collect();
    let tier = daily_reward_tier(resources);
    let mut items = BTreeMap::new();
    for (task, same_day) in pending {
        let preview = resources
            .daily_tasks
            .iter()
            .find(|entry| entry.task_id == task)
            .and_then(|entry| tier?.task_previews.get(&entry.reward_id))
            .copied();
        if let Some((_, store)) = preview.and_then(|id| grant_daily_preview(state, uid, inventory, resources, id))
        {
            if let Some(paid) = state.daily_paid_tasks.as_mut() {
                if same_day {
                    paid.tasks.push(task);
                    paid.pending.retain(|&id| id != task);
                } else if let Some(index) = paid.deferred.iter().position(|&id| id == task) {
                    paid.deferred.remove(index);
                }
            }
            items.extend(store.into_iter().map(|item| (item.guid, item)));
        } else {
        }
    }
    if let Some(rules) = resources.daily_attendance.as_ref()
        && let Some(paid) = state.daily_paid_tasks.as_ref().filter(|paid| paid.day == day)
        && let Some(att) = state.daily_attendance.as_mut().filter(|att| att.day == day)
    {
        let limit = rules
            .slots
            .saturating_sub(paid.tasks.len() as u32)
            .saturating_mul(rules.points_per_slot);
        if att.cur_progress > limit {
            att.long_term_points = att.long_term_points.saturating_add(att.cur_progress - limit);
            att.cur_progress = limit;
        }
    }
    items.into_values().collect()
}

fn append_daily_reward_update(
    out: &mut Vec<OutboundPacket>,
    before: u32,
    state: &BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    resources: &cn::profile_resources::ExtendedGameplayResources,
) {
    let day = daily_task_day(ctx.now_ms);
    let data = state.daily_task_data_notify(resources, ctx.uid, ctx.now_ms);
    if let Some(board) = state.daily_task_board.as_ref().filter(|board| board.day == day) {
        out.push(OutboundPacket::encode(
            ef::WORLD_OWNER_DAILY_TASK_NOTIFY,
            &ef::WorldOwnerDailyTaskNotify {
                filter_city_id: state.daily_task_filter_city,
                finished_daily_task_num: data.finished_num,
                task_list: board.tasks.clone(),
            },
        ));
    }
    out.push(OutboundPacket::encode(ef::DAILY_TASK_DATA_NOTIFY, &data));
    out.push(OutboundPacket::encode(
        ef::DAILY_ATTENDANCE_DATA_NOTIFY,
        &state.daily_attendance_notify(resources, ctx.now_ms),
    ));
    if !data.is_taken_score_reward
        && data.score_reward_id != 0
        && resources
            .daily_attendance
            .as_ref()
            .is_some_and(|rules| before < rules.slots && data.finished_num >= rules.slots)
    {
        out.push(OutboundPacket::encode(
            ef::DAILY_TASK_SCORE_REWARD_NOTIFY,
            &ef::DailyTaskScoreRewardNotify {
                reward_id: data.score_reward_id,
            },
        ));
    }
}

fn append_daily_reward_items(
    out: &mut Vec<OutboundPacket>,
    grants: &[(u32, Vec<bf::ItemParam>)],
    store: BTreeMap<u64, cn::StoreItem>,
) {
    let guids: BTreeMap<_, _> = store.values().map(|item| (item.item_id, item.guid)).collect();
    if !store.is_empty() {
        out.push(OutboundPacket::encode(
            cn::STORE_CHANGE_NOTIFY,
            &cn::StoreChange {
                store: 1,
                items: store.into_values().collect(),
            },
        ));
    }
    for (reason, items) in grants {
        if items.is_empty() {
            continue;
        }
        out.push(OutboundPacket::encode(
            ef::ITEM_ADD_HINT_NOTIFY,
            &ef::ItemAddHintNotify {
                reason: *reason,
                item_list: items
                    .iter()
                    .map(|item| ef::ItemHint {
                        item_id: item.item_id,
                        count: item.count,
                        guid: guids.get(&item.item_id).copied().unwrap_or_default(),
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            },
        ));
    }
}

static RESOLVED_DAILY_TASKS: OnceLock<BTreeSet<u32>> = OnceLock::new();

pub(crate) fn register_resolved_daily_tasks(tasks: impl Iterator<Item = u32>) {
    let tasks: BTreeSet<_> = tasks.collect();
    let _ = RESOLVED_DAILY_TASKS.set(tasks);
}

fn selectable_daily_task(
    resources: &cn::profile_resources::ExtendedGameplayResources,
    task: &cn::profile_resources::DailyTaskEntry,
    resolved: Option<&BTreeSet<u32>>,
) -> bool {
    let Some(resolved) = resolved else {
        return false;
    };
    resolved.contains(&task.task_id)
        && daily_reward_tier(resources)
            .and_then(|tier| tier.task_previews.get(&task.reward_id))
            .and_then(|preview| resources.daily_reward_previews.get(preview))
            .is_some_and(|items| !items.is_empty())
}

fn daily_tasks_for_city(
    resources: &cn::profile_resources::ExtendedGameplayResources,
    city_id: u32,
    uid: u32,
    now_ms: u64,
    resolved: Option<&BTreeSet<u32>>,
    retained: &[ef::DailyTaskInfo],
) -> Option<ef::WorldOwnerDailyTaskNotify> {
    let day = daily_task_day(now_ms);
    let seed = (u64::from(uid) << 32) ^ day;
    let selected_city = if city_id == 0 {
        *daily_task_cities(resources, resolved).choose(&mut StdRng::seed_from_u64(seed))?
    } else {
        city_id
    };
    let mut candidates: Vec<_> = resources
        .daily_tasks
        .iter()
        .filter(|task| task.city_id == selected_city && selectable_daily_task(resources, task, resolved))
        .collect();
    if candidates.is_empty() && retained.is_empty() {
        return None;
    }
    candidates.sort_unstable_by_key(|task| task.task_id);
    candidates.shuffle(&mut StdRng::seed_from_u64(seed ^ u64::from(selected_city)));
    let rewards = daily_reward_tier(resources);
    let slots = resources.daily_attendance.as_ref().map(|rules| rules.slots as usize)?;
    let mut task_list = retained.to_vec();
    let mut seen_ids = BTreeSet::new();
    let mut seen_pools = BTreeSet::new();
    let mut seen_groups = BTreeSet::new();
    let task_groups = |task: &cn::profile_resources::DailyTaskEntry| -> Vec<u32> {
        let mut g = if task.new_groups.is_empty() {
            task.old_groups.clone()
        } else {
            task.new_groups.clone()
        };
        if task.finish_param2 >= 100_000_000 && !g.contains(&task.finish_param2) {
            g.push(task.finish_param2);
        }
        g
    };
    for saved in retained {
        seen_ids.insert(saved.daily_task_id);
        if let Some(task) = resources
            .daily_tasks
            .iter()
            .find(|task| task.task_id == saved.daily_task_id)
        {
            if task.pool_id != 0 {
                seen_pools.insert(task.pool_id);
            }
            seen_groups.extend(task_groups(task));
        }
    }
    for &task in &candidates {
        if task_list.len() >= slots {
            break;
        }
        if !seen_ids.contains(&task.task_id) && (task.pool_id == 0 || !seen_pools.contains(&task.pool_id)) {
            let groups = task_groups(task);
            if groups.iter().any(|g| seen_groups.contains(g)) {
                continue;
            }
            seen_ids.insert(task.task_id);
            if task.pool_id != 0 {
                seen_pools.insert(task.pool_id);
            }
            seen_groups.extend(groups);
            task_list.push(ef::DailyTaskInfo {
                daily_task_id: task.task_id,
                finish_progress: task.finish_progress.max(1),
                is_finished: false,
                progress: 0,
                reward_id: rewards
                    .and_then(|tier| tier.task_previews.get(&task.reward_id))
                    .copied()
                    .unwrap_or_default(),
            });
        }
    }

    Some(ef::WorldOwnerDailyTaskNotify {
        finished_daily_task_num: 0,
        task_list,
        filter_city_id: city_id,
    })
}

fn daily_task_cities(
    resources: &cn::profile_resources::ExtendedGameplayResources,
    resolved: Option<&BTreeSet<u32>>,
) -> Vec<u32> {
    resources
        .daily_tasks
        .iter()
        .filter(|task| selectable_daily_task(resources, task, resolved))
        .map(|task| task.city_id)
        .filter(|&city| city != 0)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

impl BasicFeatureState {
    fn select_daily_task_city(
        &mut self,
        resources: &cn::profile_resources::ExtendedGameplayResources,
        city_id: u32,
        uid: u32,
        now_ms: u64,
    ) -> Option<ef::WorldOwnerDailyTaskNotify> {
        let day = daily_task_day(now_ms);
        let resolved = RESOLVED_DAILY_TASKS.get();
        if city_id != 0 && !daily_task_cities(resources, resolved).contains(&city_id) {
            return None;
        }
        let matching_board = self.daily_task_board.as_ref().filter(|board| {
            board.day == day
                && self.daily_task_filter_city == city_id
                && !board.tasks.is_empty()
                && board.tasks.iter().all(|task| {
                    resources.daily_tasks.iter().any(|entry| {
                        entry.task_id == task.daily_task_id && (city_id == 0 || entry.city_id == city_id)
                    })
                })
        });
        if let Some(board) = matching_board {
            let mut tasks = board.tasks.clone();
            let tier = daily_reward_tier(resources);
            for task in &mut tasks {
                task.reward_id = resources
                    .daily_tasks
                    .iter()
                    .find(|entry| entry.task_id == task.daily_task_id)
                    .and_then(|entry| tier?.task_previews.get(&entry.reward_id))
                    .copied()
                    .unwrap_or_default();
            }
            let assigned_city = tasks
                .first()
                .and_then(|task| {
                    resources
                        .daily_tasks
                        .iter()
                        .find(|entry| entry.task_id == task.daily_task_id)
                })
                .map_or(city_id, |entry| entry.city_id);
            tasks.retain(|task| {
                let available = task.is_finished
                    || resources.daily_tasks.iter().any(|entry| {
                        entry.task_id == task.daily_task_id && selectable_daily_task(resources, entry, resolved)
                    });

                available
            });
            if tasks.len() != board.tasks.len() {
                if let Some(repaired) =
                    daily_tasks_for_city(resources, assigned_city, uid, now_ms, resolved, &tasks)
                {
                    tasks = repaired.task_list;
                }
                if let Some(board) = self.daily_task_board.as_mut() {
                    board.tasks = tasks.clone();
                }
            }
            return Some(ef::WorldOwnerDailyTaskNotify {
                filter_city_id: city_id,
                finished_daily_task_num: self.finished_daily_count(day),
                task_list: tasks,
            });
        }
        let mut tasks = daily_tasks_for_city(resources, city_id, uid, now_ms, resolved, &[])?;
        let same_day = self.daily_task_board.as_ref().is_some_and(|board| board.day == day);
        if same_day && self.daily_paid_tasks.as_ref().is_none_or(|paid| paid.day != day) {
            let previous = self.daily_task_board.clone();
            self.ensure_daily_paid_tasks(day, previous.as_ref());
        }
        self.daily_task_filter_city = city_id;
        let revision = self
            .daily_task_board
            .as_ref()
            .map_or(1, |board| board.revision.saturating_add(1));
        self.daily_task_board = Some(SavedDailyTaskBoard {
            day,
            revision,
            tasks: tasks.task_list.clone(),
            ..Default::default()
        });
        if same_day {
            tasks.finished_daily_task_num = self.finished_daily_count(day);
        }
        Some(tasks)
    }
}

fn reliquary_filter_state_packet(state: &BasicFeatureState) -> OutboundPacket {
    OutboundPacket::encode(
        ef::RELIC_SIDE_FILTER_NOTIFY,
        &ef::RelicSideFilterNotify {
            uint32_pair_list: state.relic_side_filters.clone(),
        },
    )
}

pub(crate) fn login_bootstrap_packets(
    state: &mut BasicFeatureState,
    uid: u32,
    now_ms: u64,
) -> Vec<OutboundPacket> {
    let profile_res = cn::profile_resources::loaded();
    let mut out = Vec::with_capacity(16);
    out.push(reliquary_filter_state_packet(state));
    if state.music_game_settings.is_some() || !state.music_game_mods.is_empty() {
        out.push(OutboundPacket::encode(
            ef::MUSIC_GAME_BOOK_ALL_DATA_NOTIFY,
            &ef::MusicGameBookAllDataNotify {
                setting: state.music_game_settings.clone(),
                game_id_list: state.music_game_mods.clone(),
            },
        ));
    }
    let wskin_notify = build_weapon_skin_notify(state, now_ms);
    if !wskin_notify.info_list.is_empty() {
        out.push(OutboundPacket::encode(
            bf::AVATAR_WEAPON_SKIN_DATA_NOTIFY,
            &wskin_notify,
        ));
    }
    if !state.anchor_points.is_empty() {
        out.push(OutboundPacket::encode(
            bf::ANCHOR_POINT_DATA_NOTIFY,
            &bf::AnchorPointDataNotify {
                anchor_point_list: state.anchor_points.values().cloned().collect(),
            },
        ));
    }
    if !state.map_marks.is_empty() {
        out.push(OutboundPacket::encode(
            bf::ALL_MARK_POINT_NOTIFY,
            &bf::AllMarkPointNotify {
                mark_list: state.map_marks.clone(),
            },
        ));
    }
    if let Some(res) = profile_res.as_deref() {
        if let Some(snez) = &res.snezhnaya_content {
            if !snez.topics.is_empty() {
                let now_sec = (now_ms / 1000) as u32;
                let topic_infos: Vec<ef::TpsGlassesInfo> = snez
                    .topics
                    .iter()
                    .filter(|t| t.cursor > 0)
                    .map(|t| ef::TpsGlassesInfo {
                        glasses_id: t.cursor,
                        progress: t.cursor,
                        timestamp: now_sec,
                        glasses_id_list: t.options.clone(),
                        tps_glasses_id: t.id,
                    })
                    .collect();
                if !topic_infos.is_empty() {
                    out.push(OutboundPacket::encode(
                        ef::TPS_GLASSES_NOTIFY,
                        &ef::TpsGlassesNotify {
                            tps_glasses_entry: Some(ef::TpsGlassesEntry {
                                tps_glasses_info_list: topic_infos,
                            }),
                        },
                    ));
                }
            }
            if !snez.ice_gadgets.is_empty() || !snez.ice_creature_ids.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::ICE_CREATURE_ALL_INFO_UPDATE_NOTIFY,
                    &build_ice_creature_all_info(state, snez, true),
                ));
            }
            if !snez.tps_ammo_pools.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::TPS_REGIONAL_PLAY_SUPPLY_INFO_NOTIFY,
                    &ef::TpsRegionalPlaySupplyInfoNotify {
                        regional_supply_entry_list: snez
                            .tps_ammo_pools
                            .iter()
                            .map(|p| ef::RegionalSupplyEntry {
                                ammunition_config_id: p.id,
                                regional_supply_id: p.limit,
                            })
                            .collect(),
                    },
                ));
            }
            if !snez.mercenaries.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::TPS_MERCENARIES_INFO_UPDATE_NOTIFY,
                    &ef::TpsMercenariesInfoUpdateNotify {
                        tps_mercenaries_info: Some(ef::TpsMercenariesInfo::open_levels(snez.mercenaries.clone())),
                    },
                ));
            }
            if !snez.train_stations.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::SNEZHNAYA_TRAIN_STATE_NOTIFY,
                    &ef::SnezhnayaTrainStateNotify {
                        reached_station_list: snez.train_stations.clone(),
                        state: 0,
                        ..Default::default()
                    },
                ));
            }
        }
        if let Some(cards) = &res.gcg_decks {
            out.push(OutboundPacket::encode(
                bf::GCG_DS_DATA_NOTIFY,
                &gcg_deck_snapshot(state, cards),
            ));
            out.extend(gcg_growth_snapshot(cards));
            if !cards.invitation_levels.is_empty() {
                out.push(OutboundPacket::encode(
                    bf::GCGTC_TAVERN_CHALLENGE_DATA_NOTIFY,
                    &bf::GCGTCTavernChallengeDataNotify {
                        tavern_challenge_list: cards
                            .invitation_levels
                            .iter()
                            .map(|(&character_id, levels)| bf::GCGTCTavernChallengeData {
                                character_id,
                                unlock_level_id_list: levels.clone(),
                            })
                            .collect(),
                    },
                ));
            }
            if !cards.world_challenge_ids.is_empty() || !cards.boss_challenges.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::GCG_LEVEL_CHALLENGE_NOTIFY,
                    &ef::GCGLevelChallengeNotify {
                        unlock_world_challenge_list: cards.world_challenge_ids.clone(),
                        unlock_boss_challenge_list: cards
                            .boss_challenges
                            .iter()
                            .map(|(&id, levels)| ef::GCGBossChallengeData {
                                id,
                                unlock_level_id_list: levels.clone(),
                            })
                            .collect(),
                        level_list: Vec::new(),
                    },
                ));
            }
            let week_refresh = ((now_ms / 1000) as u32).saturating_add(7 * 86_400);
            let (tavern_npcs, week_challenges) = roll_weekly_gcg_guests(cards);
            state.gcg_weekly_guests = tavern_npcs.clone();
            out.push(OutboundPacket::encode(
                ef::GCG_WEEK_CHALLENGE_INFO_NOTIFY,
                &ef::GCGWeekChallengeInfoNotify {
                    is_notify_npc_change: false,
                    challenge_info_list: week_challenges,
                    next_refresh_time: week_refresh,
                    gcg_week_reward_id: 0,
                    item_param_list: Vec::new(),
                },
            ));
            if !tavern_npcs.is_empty() {
                out.push(OutboundPacket::encode(
                    bf::GCG_TAVERN_NPC_INFO_NOTIFY,
                    &bf::GcgTavernNpcInfoNotify {
                        gcg_tavern_npc_info_list: tavern_npcs,
                        main_gcg_tavern_npc_info_list: Vec::new(),
                        character_npc: state.gcg_active_invite.map(|inv| bf::GcgTavernNpcInfo {
                            id: inv.character,
                            level_id: inv.level,
                            scene_point_id: inv.seat,
                        }),
                    },
                ));
            }
        }
        if let Some(blossom_res) = &res.blossom_camps {
            roll_regional_blossoms(state, blossom_res);
            out.extend(blossom_sync_packets(state));
        }
        if let Some(inv) = &res.investigations {
            out.extend(investigation_snapshots(state, inv));
        }
        if !res.offerings.is_empty() {
            out.push(offering_data_notify_packet(state, &res.offerings));
            if !res.offering_quest_global_vars.is_empty() {
                let mut vars: BTreeMap<u32, i32> = res.offering_quest_global_vars.iter().copied().collect();
                if let Some(snez) = &res.snezhnaya_content {
                    vars.extend(snez.train_clear_vars.iter().map(|&id| (id, 0)));
                    for &v in &snez.train_unlock_vars {
                        if v > 0 {
                            vars.entry(v).or_insert(1);
                        }
                    }
                }
                if let Some(quests) = &res.all_quests {
                    vars.extend(quests.traveler_resonance_quest_globals.iter().copied());
                }
                let var_list: Vec<cn::quests::QuestGlobalVar> = vars
                    .into_iter()
                    .map(|(key, value)| cn::quests::QuestGlobalVar { key, value })
                    .collect();
                out.push(OutboundPacket::encode(
                    cn::quests::QUEST_GLOBAL_VAR_NOTIFY,
                    &cn::quests::QuestGlobalVarNotify { var_list },
                ));
            }
            if !res.offering_gadget_chain_levels.is_empty() {
                out.push(OutboundPacket::encode(
                    bf::GADGET_CHAIN_LEVEL_UPDATE_NOTIFY,
                    &bf::GadgetChainLevelUpdateNotify {
                        gadget_chain_level_map: res.offering_gadget_chain_levels.clone(),
                    },
                ));
            }
            if let Some(rep) = &res.reputation {
                if !rep.cities.is_empty() {
                    out.push(OutboundPacket::encode(
                        bf::CITY_REPUTATION_DATA_NOTIFY,
                        &bf::CityReputationDataNotify {
                            simple_info_list: rep
                                .cities
                                .iter()
                                .map(|c| bf::CityReputationSimpleInfo {
                                    level: c.max_level.max(1),
                                    city_id: c.city_id,
                                })
                                .collect(),
                        },
                    ));
                }
                if !rep.tribal_ids.is_empty() {
                    out.push(OutboundPacket::encode(
                        bf::REPUTATION_BRIEF_NOTIFY,
                        &bf::ReputationBriefNotify {
                            reputation_id_list: rep.tribal_ids.clone(),
                        },
                    ));
                }
            }
            if let Some(anec) = &res.anecdotes {
                if !anec.area_ids.is_empty() {
                    out.push(OutboundPacket::encode(
                        bf::ANECDOTE_AREA_INFO_UPDATE_NOTIFY,
                        &bf::AnecdoteAreaInfoUpdateNotify {
                            anecdote_area_info: Some(bf::AnecdoteAreaInfo {
                                unlock_area_list: anec.area_ids.clone(),
                            }),
                        },
                    ));
                }
            }
        }
        if let Some(legends) = &res.local_legends
            && (!legends.groups.is_empty() || !legends.legends.is_empty())
        {
            out.push(gallant_path_snapshot(legends));
            for &id in &legends.watcher_ids {
                if mare_watcher(id) {
                    out.push(OutboundPacket::encode(
                        ef::UPDATE_WORLD_WATCHER_NOTIFY,
                        &state.mare_progress(id),
                    ));
                }
            }
        }
        if let Some(ext) = &res.extended_gameplay {
            if !ext.furniture_formulas.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::UNLOCKED_FURNITURE_FORMULA_DATA_NOTIFY,
                    &ef::UnlockedFurnitureFormulaDataNotify {
                        furniture_id_list: ext.furniture_formulas.clone(),
                        is_all: true,
                    },
                ));
            }
            if !ext.furniture_suites.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::UNLOCKED_FURNITURE_SUITE_DATA_NOTIFY,
                    &ef::UnlockedFurnitureSuiteDataNotify {
                        furniture_suite_id_list: ext.furniture_suites.clone(),
                        is_all: true,
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                ef::HOME_BLUEPRINT_INFO_NOTIFY,
                &ef::HomeBlueprintInfoNotify {
                    home_state_flag: state
                        .home_blueprint_friend_options
                        .as_ref()
                        .is_none_or(|options| options.is_active_home),
                    home_flag: state
                        .home_blueprint_friend_options
                        .as_ref()
                        .is_none_or(|options| options.is_enabled_home),
                },
            ));
            out.push(OutboundPacket::encode(
                ef::COOK_GRADE_DATA_NOTIFY,
                &ef::CookGradeDataNotify { grade: 10 },
            ));
            if ext.latest_tower_schedule != 0 {
                let now_s = (now_ms / 1000) as u32;
                out.push(OutboundPacket::encode(
                    ef::TOWER_BRIEF_DATA_NOTIFY,
                    &ef::TowerBriefDataNotify {
                        next_schedule_change_time: now_s.saturating_add(30 * 86_400),
                        tower_config_id: 1,
                        config_id: 1,
                        tower_group_id: 1,
                        schedule_start_time: now_s.saturating_sub(86_400),
                        tower_entry_id: 1,
                        tower_schedule_id: ext.latest_tower_schedule,
                        is_finished_entrance_floor: true,
                    },
                ));
                if !ext.tower_floors.is_empty() {
                    let tower_floor_record_list = ext
                        .tower_floors
                        .iter()
                        .copied()
                        .map(|floor_id| ef::TowerFloorRecord {
                            floor_star_reward_progress: 9,
                            floor_id,
                            passed_level_map: [(1, 3), (2, 3), (3, 3)].into_iter().collect(),
                        })
                        .collect();
                    out.push(OutboundPacket::encode(
                        ef::TOWER_ALL_DATA_RSP,
                        &ef::TowerAllDataRsp {
                            tower_type_id: 1,
                            retcode: 0,
                            is_first_interact: false,
                            tower_floor_record_list,
                            tower_schedule_id: ext.latest_tower_schedule,
                            is_finished_entrance_floor: true,
                            tower_config_id: 1,
                            next_schedule_change_time: now_s.saturating_add(30 * 86_400),
                            tower_group_id: 1,
                            tower_id: 1,
                            tower_entry_id: 1,
                            schedule_start_time: now_s.saturating_sub(86_400),
                            tower_skip_floor_state: 2,
                        },
                    ));
                }
            }
            if !ext.fireworks_ids.is_empty() {
                let fireworks_reform_data_list = ext
                    .fireworks_ids
                    .iter()
                    .copied()
                    .map(|id| {
                        state.extended.fireworks_reforms.get(&id).cloned().unwrap_or_else(|| {
                            ef::FireworksReformData {
                                id,
                                reform_param_list: Vec::new(),
                            }
                        })
                    })
                    .collect();
                out.push(OutboundPacket::encode(
                    ef::FIREWORKS_REFORM_DATA_NOTIFY,
                    &ef::FireworksReformDataNotify {
                        fireworks_reform_data_list,
                    },
                ));
                out.push(OutboundPacket::encode(
                    ef::FIREWORKS_LAUNCH_DATA_NOTIFY,
                    &crate::extended_features::fireworks_launch_data(&state.extended),
                ));
            }
            if let Some(&bgm_id) = ext.home_bgm_ids.first() {
                out.push(OutboundPacket::encode(
                    ef::HOME_CHANGE_BGM_NOTIFY,
                    &ef::HomeChangeBgmNotify {
                        bgm_id: if ext.home_bgm_ids.contains(&state.extended.home_bgm_id) {
                            state.extended.home_bgm_id
                        } else {
                            bgm_id
                        },
                    },
                ));
            }
            let now_s = (now_ms / 1000) as u32;
            if !ext.personal_lines.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::PERSONAL_LINE_ALL_DATA_RSP,
                    &build_personal_line_all_data(ext),
                ));
            }
            if !ext.coop_chapters.is_empty() || !ext.coop_chapters_full.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::COOP_DATA_NOTIFY,
                    &build_coop_data_notify(ext),
                ));
            }
            if !ext.quest_event_archives.is_empty() {
                out.push(OutboundPacket::encode(
                    ef::QUEST_EVENT_ARCHIVE_INFO_UPDATE_NOTIFY,
                    &build_quest_event_archive_notify(ext),
                ));
            }
            out.push(OutboundPacket::encode(
                ef::HOME_RESOURCE_NOTIFY,
                &ef::HomeResourceNotify {
                    home_coin: Some(ef::HomeResource {
                        next_refresh_time: now_s.saturating_add(3600),
                        store_value: 2400,
                        store_limit: 2400,
                    }),
                    fetter_exp: Some(ef::HomeResource {
                        next_refresh_time: now_s.saturating_add(3600),
                        store_value: 500,
                        store_limit: 500,
                    }),
                },
            ));
            if !ext.home_modules.is_empty() {
                for &module_id in &ext.home_modules {
                    out.push(OutboundPacket::encode(
                        ef::HOME_MODULE_UNLOCK_NOTIFY,
                        &ef::HomeModuleUnlockNotify { module_id },
                    ));
                }
                let module_info_list = ext
                    .home_modules
                    .iter()
                    .map(|&module_id| ef::HomeModuleComfortInfo {
                        module_id,
                        room_scene_comfort_value: 20000,
                        world_scene_block_comfort_value_list: vec![20000; 4],
                    })
                    .collect();
                out.push(OutboundPacket::encode(
                    ef::HOME_COMFORT_INFO_NOTIFY,
                    &ef::HomeComfortInfoNotify { module_info_list },
                ));
            }
            if ext.daily_attendance.is_some() {
                state.reset_daily_attendance_on_login(now_ms);
            }
            if let Some(tasks) = state.select_daily_task_city(ext, state.daily_task_filter_city, uid, now_ms) {
                out.push(OutboundPacket::encode(
                    ef::DAILY_MARK_NOTIFY,
                    &ef::DailyMarkNotify {
                        city_id_list: daily_task_cities(ext, RESOLVED_DAILY_TASKS.get()),
                    },
                ));
                out.push(OutboundPacket::encode(ef::WORLD_OWNER_DAILY_TASK_NOTIFY, &tasks));
            }
            out.push(OutboundPacket::encode(
                ef::DAILY_TASK_DATA_NOTIFY,
                &state.daily_task_data_notify(ext, uid, now_ms),
            ));
            out.push(OutboundPacket::encode(
                ef::DAILY_ATTENDANCE_DATA_NOTIFY,
                &state.daily_attendance_notify(ext, now_ms),
            ));
            out.push(OutboundPacket::encode(
                ef::WORLD_ALL_ROUTINE_TYPE_NOTIFY,
                &ef::WorldAllRoutineTypeNotify {
                    world_routine_type_list: (1..=3)
                        .map(|routine_type| ef::WorldRoutineTypeInfo {
                            routine_type,
                            next_refresh_time: now_s.saturating_add(7 * 86_400),
                        })
                        .collect(),
                },
            ));
            out.push(OutboundPacket::encode(
                ef::MIRACLE_RING_DATA_NOTIFY,
                &ef::MiracleRingDataNotify {
                    miracle_config_id: 1,
                    is_gadget_created: false,
                    last_take_reward_time: 0,
                    miracle_entry_id: 1,
                    gadget_entity_id: 0,
                },
            ));
        }
        if !res.compound_ids.is_empty() || !state.compound_queues.is_empty() {
            out.push(OutboundPacket::encode(
                bf::COMPOUND_DATA_NOTIFY,
                &bf::CompoundDataNotify {
                    unlock_compound_list: res.compound_ids.clone(),
                    compound_que_data_list: state.compound_queues.clone(),
                },
            ));
        }
        if let Some(ach) = &res.achievements
            && !ach.achievements.is_empty()
        {
            let all_ach: Vec<bf::AchievementProto> = ach
                .achievements
                .iter()
                .map(|&(id, progress)| bf::AchievementProto {
                    status: 3,
                    id,
                    cur_progress: progress,
                    finish_timestamp: 1,
                    total_progress: progress,
                })
                .collect();
            let full = bf::AchievementAllDataNotify {
                achievement_list: all_ach,
                reward_taken_goal_id_list: ach.goal_ids.clone(),
            };
            if full.encoded_len() <= 58_000 {
                out.push(OutboundPacket::encode(bf::ACHIEVEMENT_ALL_DATA_NOTIFY, &full));
            } else {
                const CHUNK: usize = 3500;
                let mut chunks = full.achievement_list.chunks(CHUNK);
                let first = chunks.next().map_or_else(Vec::new, |c| c.to_vec());
                out.push(OutboundPacket::encode(
                    bf::ACHIEVEMENT_ALL_DATA_NOTIFY,
                    &bf::AchievementAllDataNotify {
                        achievement_list: first,
                        reward_taken_goal_id_list: ach.goal_ids.clone(),
                    },
                ));
                for chunk in chunks {
                    out.push(OutboundPacket::encode(
                        bf::ACHIEVEMENT_UPDATE_NOTIFY,
                        &bf::AchievementUpdateNotify {
                            achievement_list: chunk.to_vec(),
                        },
                    ));
                }
            }
        }
        if let Some(recipes) = &res.recipes {
            if !recipes.cook_recipes.is_empty() {
                out.push(OutboundPacket::encode(
                    bf::COOK_DATA_NOTIFY,
                    &bf::CookDataNotify {
                        grade: 0,
                        recipe_data_list: recipes
                            .cook_recipes
                            .iter()
                            .map(|&(recipe_id, proficiency)| bf::CookRecipeData { recipe_id, proficiency })
                            .collect(),
                    },
                ));
            }
            if !recipes.forge_ids.is_empty() {
                out.push(forge_snapshot(state, recipes));
            }
        }
    }
    out
}

fn advance_forge_queues(state: &mut BasicFeatureState, now_s: u32) -> HashMap<u32, bf::ForgeQueueData> {
    let mut changed = HashMap::new();
    for q in state.forge_queues.values_mut() {
        let total_finish = q.total_finish_timestamp;
        let unfinish = q.unfinish_count;
        let next_finish = q.next_finish_timestamp;
        if unfinish == 0 {
            continue;
        }
        if total_finish != 0 && now_s >= total_finish {
            q.finish_count = q.finish_count.saturating_add(unfinish);
            q.unfinish_count = 0;
            q.next_finish_timestamp = 0;
            q.total_finish_timestamp = 0;
            changed.insert(q.queue_id, q.clone());
        } else if next_finish != 0 && now_s >= next_finish {
            let unit_time = cn::profile_resources::loaded()
                .and_then(|res| res.forge_entries.get(&q.forge_id).map(|e| e.forge_time))
                .unwrap_or(5)
                .max(1);
            let done_now = (1 + (now_s.saturating_sub(next_finish) / unit_time)).min(unfinish);
            q.finish_count = q.finish_count.saturating_add(done_now);
            q.unfinish_count = unfinish.saturating_sub(done_now);
            if q.unfinish_count == 0 {
                q.next_finish_timestamp = 0;
                q.total_finish_timestamp = 0;
            } else {
                q.next_finish_timestamp = next_finish.saturating_add(done_now.saturating_mul(unit_time));
            }
            changed.insert(q.queue_id, q.clone());
        }
    }
    changed
}

pub(crate) fn forge_queue_update(state: &mut BasicFeatureState, now_ms: u64) -> Option<bf::ForgeQueueDataNotify> {
    let forge_queue_map = advance_forge_queues(state, (now_ms / 1000) as u32);
    (!forge_queue_map.is_empty()).then_some(bf::ForgeQueueDataNotify {
        removed_forge_queue_list: Vec::new(),
        forge_queue_map,
    })
}

fn grant_material_item(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    item_id: u32,
    delta: u32,
) -> cn::StoreItem {
    if let Some(existing) = ctx
        .inventory
        .values()
        .find(|item| item.item_id == item_id && item.material.is_some())
    {
        let mut updated = existing.clone();
        if let Some(mat) = &mut updated.material {
            mat.count = mat.count.saturating_add(delta);
        }
        return updated;
    }
    let guid = state.next_crafted_guid;
    state.next_crafted_guid = state.next_crafted_guid.saturating_add(1);
    cn::StoreItem {
        item_id,
        guid,
        equipment: None,
        material: Some(cn::MaterialItem { count: delta.max(1) }),
        beyond_material: None,
        facility: None,
        furniture: None,
        tps_weapon: None,
    }
}

fn claim_expeditions(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    profile: &cn::profile_resources::ExpeditionsResources,
    req: &bf::AvatarExpeditionGetRewardReq,
    stack_limit: impl Fn(u32) -> Option<u32>,
) -> Result<(Vec<bf::AvatarExpeditionRewardInfo>, Vec<cn::StoreItem>), String> {
    let mut selected: Vec<_> = state
        .expeditions
        .iter()
        .filter(|&(&guid, assignment)| {
            (req.is_claim_all || guid == req.avatar_guid)
                && assignment.state == bf::AVATAR_EXPEDITION_FINISH_WAIT_REWARD
        })
        .collect();
    selected.sort_unstable_by_key(|&(&guid, _)| guid);
    if selected.is_empty() {
        return Err("".into());
    }
    let mut claims = Vec::new();
    let mut totals = BTreeMap::<u32, (u32, u32)>::new();
    for (&avatar_guid, assignment) in selected {
        let bounds = profile
            .expeditions
            .iter()
            .find(|entry| entry.id == assignment.exp_id)
            .and_then(|entry| entry.rewards_by_hour.get(&assignment.hour_time))
            .filter(|bounds| !bounds.is_empty())
            .ok_or("")?;
        let mut item_list = Vec::with_capacity(bounds.len());
        for &[item_id, min, max] in bounds {
            if item_id == 0 || min == 0 || max < min {
                return Err(String::new());
            }
            let count = rand::random_range(min..=max);
            let (total, maximum) = totals.entry(item_id).or_default();
            *total = total.checked_add(count).ok_or("")?;
            *maximum = maximum.checked_add(max).ok_or("")?;
            item_list.push(bf::ItemParam { item_id, count });
        }
        claims.push(bf::AvatarExpeditionRewardInfo {
            basic_info: Some(bf::AvatarExpeditionBasicInfo {
                avatar_guid,
                exp_id: assignment.exp_id,
                hour_time: assignment.hour_time,
                shorten_ratio: assignment.shorten_ratio,
            }),
            item_list,
            extra_item_list: Vec::new(),
        });
    }
    let mut grants = Vec::with_capacity(totals.len());
    for (item_id, (count, maximum)) in totals {
        let cap = stack_limit(item_id).ok_or("")?;
        let current = state
            .item_count_overrides
            .get(&item_id)
            .copied()
            .or_else(|| {
                ctx.inventory
                    .values()
                    .find_map(|item| (item.item_id == item_id).then_some(item.material.as_ref()?.count))
            })
            .unwrap_or_default();
        if maximum > cap.saturating_sub(current) {
            return Err(String::new());
        }
        grants.push((item_id, count, cap));
    }
    let store = grants
        .into_iter()
        .filter_map(|(item_id, count, cap)| {
            grant_bag_material_with_limit(state, ctx.uid, ctx.inventory, item_id, count, cap)
        })
        .collect();
    for claim in &claims {
        if let Some(info) = claim.basic_info.as_ref() {
            state.expeditions.remove(&info.avatar_guid);
        }
    }
    Ok((claims, store))
}

fn cook(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    req: bf::PlayerCookReq,
    rng: &mut impl rand::Rng,
) -> Result<Vec<OutboundPacket>, i32> {
    use rand::distr::{Distribution, weighted::WeightedIndex};
    let profile = cn::profile_resources::loaded().ok_or(-1)?;
    let shops = profile.shops.as_ref().ok_or(-1)?;
    let errors = &shops.errors;
    let recipes = profile.recipes.as_ref().ok_or(errors.unavailable)?;
    let recipe_id = req.recipe_id;
    let entry = recipes.cooking.get(&recipe_id).ok_or(errors.unavailable)?;
    let outputs = profile.cook_outputs.get(&recipe_id).ok_or(errors.unavailable)?;
    let &(_, proficiency) = recipes
        .cook_recipes
        .iter()
        .find(|&&(id, _)| id == recipe_id)
        .ok_or(errors.unavailable)?;
    let quality = req.qte_quality as usize;
    let count = req.cook_count;
    if count == 0
        || quality > outputs.len()
        || outputs.is_empty()
        || outputs.len() != entry.amounts.len()
        || entry.inputs.is_empty()
    {
        return Err(errors.invalid_count);
    }
    let auto = WeightedIndex::new(&entry.auto_weights).map_err(|_| errors.unavailable)?;
    let capacity = outputs.iter().try_fold(0u64, |sum, &id| {
        astralia_protocol::resource::catalogs::items::profile_stack_limit(id)
            .map(|limit| sum + u64::from(limit))
            .ok_or_else(|| errors.unavailable)
    })?;
    if u64::from(count) > capacity {
        return Err(errors.limit);
    }
    let mut rewards = BTreeMap::new();
    for _ in 0..count {
        let index = quality.checked_sub(1).unwrap_or_else(|| auto.sample(rng));
        let item = *outputs.get(index).ok_or(errors.unavailable)?;
        let total = rewards.entry(item).or_insert(0u32);
        *total = total.checked_add(entry.amounts[index]).ok_or(errors.limit)?;
    }
    if let Some(bonus) = entry.talent_outputs.get(&req.assist_avatar) {
        if bonus.duplicate {
            for amount in rewards.values_mut() {
                *amount = amount.checked_mul(2).ok_or(errors.limit)?;
            }
        } else {
            let item = bonus.item.filter(|id| outputs.contains(id)).ok_or(errors.unavailable)?;
            let total = rewards.entry(item).or_default();
            *total = total.checked_add(count).ok_or(errors.limit)?;
        }
    }
    if let Some(&(special, _)) = entry.replacements.get(&req.assist_avatar) {
        let total = rewards.entry(special).or_default();
        *total = total.checked_add(count).ok_or(errors.limit)?;
    }
    let mut packets = shops::apply_inventory(state, ctx.uid, ctx.inventory, shops, BTreeMap::new(), &rewards)?;
    packets.retain(|packet| packet.cmd_id != ef::ITEM_ADD_HINT_NOTIFY);
    packets.push(OutboundPacket::encode(
        bf::PLAYER_COOK_RSP,
        &bf::PlayerCookRsp {
            recipe_data: Some(bf::CookRecipeData { recipe_id, proficiency }),
            cook_count: count,
            qte_quality: req.qte_quality,
            item_list: rewards
                .into_iter()
                .map(|(item_id, count)| bf::ItemParam { item_id, count })
                .collect(),
            ..Default::default()
        },
    ));
    Ok(packets)
}

pub(crate) fn synthesis_command(
    request: &bf::CombineReq,
) -> Result<astralia_core::domain::Command, bf::CombineRsp> {
    let reject = |retcode| bf::CombineRsp {
        retcode,
        combine_id: request.combine_id,
        avatar_guid: request.avatar_guid,
        combine_count: request.combine_count,
        ..Default::default()
    };
    let resources = cn::profile_resources::loaded().ok_or_else(|| reject(5))?;
    let recipe = resources.combines.get(&request.combine_id).ok_or_else(|| reject(5))?;
    if astralia_protocol::resource::items::is_unpresentable(recipe.result_id) {
        return Err(reject(5));
    }
    let count = request.combine_count;
    if !(1..=9999).contains(&count) {
        return Err(reject(630));
    }
    let mut inputs = Vec::with_capacity(recipe.cost_items.len() + 1);
    for &(id, unit) in &recipe.cost_items {
        inputs.push((id, unit.checked_mul(count).ok_or_else(|| reject(630))?));
    }
    if recipe.mora > 0 {
        if resources.mora_item_id == 0 {
            return Err(reject(5));
        }
        inputs.push((
            resources.mora_item_id,
            recipe.mora.checked_mul(count).ok_or_else(|| reject(630))?,
        ));
    }
    let output = recipe
        .result_count
        .max(1)
        .checked_mul(count)
        .ok_or_else(|| reject(630))?;
    Ok(astralia_core::domain::Command::Synthesize {
        recipe: request.combine_id,
        avatar: request.avatar_guid,
        count,
        inputs,
        output: (recipe.result_id, output),
    })
}

pub(crate) fn is_resin_combine(body: &[u8]) -> bool {
    bf::CombineReq::decode(body).ok().is_some_and(|request| {
        cn::profile_resources::loaded().is_some_and(|profile| {
            profile
                .blossom_camps
                .as_ref()
                .and_then(|r| r.resin_exchange.as_ref())
                .zip(profile.combines.get(&request.combine_id))
                .is_some_and(|(resin, recipe)| {
                    resin.condensed_resin_item != 0 && recipe.result_id == resin.condensed_resin_item
                })
        })
    })
}

fn combine_resin(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    request: &bf::CombineReq,
) -> Result<Vec<OutboundPacket>, bf::CombineRsp> {
    let invalid = |retcode| bf::CombineRsp {
        retcode,
        combine_id: request.combine_id,
        avatar_guid: request.avatar_guid,
        combine_count: request.combine_count,
        ..Default::default()
    };
    let astralia_core::domain::Command::Synthesize { inputs, output, .. } = synthesis_command(request)? else {
        return Err(invalid(5));
    };
    let profile = cn::profile_resources::loaded().ok_or_else(|| invalid(5))?;
    let resources = profile.blossom_camps.as_ref().ok_or_else(|| invalid(5))?;
    let exchange = resources.resin_exchange.as_ref().ok_or_else(|| invalid(5))?;
    let shops = profile.shops.as_ref().ok_or_else(|| invalid(5))?;
    let mut resin = blossom_resin_at(state, resources, ctx.now_ms).ok_or_else(|| invalid(5))?;
    let mut materials = BTreeMap::<u32, u32>::new();
    let mut resin_cost = 0u32;
    for &(id, quantity) in &inputs {
        let total = if id == exchange.original_resin_item {
            &mut resin_cost
        } else {
            materials.entry(id).or_default()
        };
        *total = total.checked_add(quantity).ok_or_else(|| invalid(630))?;
    }
    if resin_cost == 0 || output.0 != exchange.condensed_resin_item {
        return Err(invalid(5));
    }
    resin
        .spend(resin_cost, ctx.now_ms, resources.resin_recharge_seconds)
        .map_err(invalid)?;
    let mut out = shops::apply_inventory(
        state,
        ctx.uid,
        ctx.inventory,
        shops,
        materials,
        &BTreeMap::from([output]),
    )
    .map_err(invalid)?;
    state.blossom_resin = Some(resin);
    if let Some(gameplay) = profile.extended_gameplay.as_ref() {
        out.extend(state.attendance_after_resin_spent(gameplay, ctx.now_ms, resin_cost));
    }
    let result = bf::ItemParam {
        item_id: output.0,
        count: output.1,
    };
    out.extend(blossom_resin_packets(state, ctx.now_ms));
    out.push(OutboundPacket::encode(
        bf::COMBINE_RSP,
        &bf::CombineRsp {
            cost_item_list: inputs
                .into_iter()
                .map(|(item_id, count)| bf::ItemParam { item_id, count })
                .collect(),
            result_item_list: vec![result.clone()],
            absolute_result_item_list: vec![result],
            ..invalid(0)
        },
    ));
    Ok(out)
}

fn roll_strongbox_reliquary(
    gameplay: &cn::profile_resources::ExtendedGameplayResources,
    recipe: &cn::profile_resources::ReliquaryDecomposeEntry,
    guid: u64,
    rng: &mut impl rand::Rng,
) -> Option<cn::StoreItem> {
    use rand::distr::{Distribution, weighted::WeightedIndex};

    let outputs = WeightedIndex::new(recipe.outputs.iter().map(|row| u64::from(row.weight))).ok()?;
    let output = &recipe.outputs[outputs.sample(rng)];
    roll_reliquary(gameplay, output, guid, rng)
}

fn roll_reliquary(
    gameplay: &cn::profile_resources::ExtendedGameplayResources,
    output: &cn::profile_resources::ReliquaryDecomposeOutput,
    guid: u64,
    rng: &mut impl rand::Rng,
) -> Option<cn::StoreItem> {
    use rand::distr::{Distribution, weighted::WeightedIndex};
    let main_pool = gameplay.reliquary_main_pools.get(&output.main_depot)?;
    let main_weights = WeightedIndex::new(main_pool.iter().map(|row| u64::from(row.2))).ok()?;
    let (main_prop, main_type, _) = main_pool[main_weights.sample(rng)];
    let mut affixes = if output.initial_affix_count == 0 {
        Vec::new()
    } else {
        gameplay.reliquary_affix_pools.get(&output.affix_depot)?.clone()
    };
    affixes.retain(|row| row.1 != main_type);
    let mut append_props = Vec::with_capacity(output.initial_affix_count);
    for _ in 0..output.initial_affix_count {
        let weights = WeightedIndex::new(affixes.iter().map(|row| u64::from(row.2))).ok()?;
        let (id, prop, _) = affixes[weights.sample(rng)];
        append_props.push(id);
        affixes.retain(|row| row.1 != prop);
    }
    Some(cn::StoreItem {
        item_id: output.item_id,
        guid,
        material: None,
        beyond_material: None,
        facility: None,
        furniture: None,
        tps_weapon: None,
        equipment: Some(cn::EquipmentItem {
            weapon: None,
            is_locked: false,
            reliquary: Some(cn::ReliquaryItem {
                level: output.initial_level,
                main_prop,
                append_props,
                ..Default::default()
            }),
        }),
    })
}

pub(crate) fn handle_gcg_challenge(
    state: &mut BasicFeatureState,
    uid: u32,
    cmd_id: u16,
    body: &[u8],
    cards: Option<&cn::profile_resources::GcgDeckResources>,
    scene_ready_for_duel: bool,
) -> Vec<OutboundPacket> {
    let is_check_reward = cmd_id == ef::GCG_INVITE_LEVEL_TYPE_REQ;
    let (level_type, level_id, config_id) = if is_check_reward {
        let req = ef::GCGInviteLevelTypeReq::decode(body).unwrap_or_default();
        (req.level_type, req.level_id, req.config_id)
    } else {
        let req = ef::GcgClearReq::decode(body).unwrap_or_default();
        (req.level_type, req.level_id, req.config_id)
    };
    let resolved_level = cards
        .ok_or(crate::gcg::GcgStartError::MissingDuelDefinition)
        .and_then(|cards| crate::gcg::challenge_level(cards, level_type, level_id, config_id));
    let mut out = Vec::new();
    let starting_duel = resolved_level.is_ok_and(|level| {
        state.gcg_duel.as_ref().is_some_and(|duel| {
            duel.is_loading()
                && duel.game_id == level
                && duel.config_id == config_id
                && duel.level_type == level_type
        })
    });
    let started = resolved_level.and_then(|resolved_level| {
        if starting_duel {
            return Ok(None);
        }
        if !scene_ready_for_duel {
            return Err(crate::gcg::GcgStartError::DuelSceneUnavailable);
        }
        let cards = cards.ok_or(crate::gcg::GcgStartError::MissingDuelDefinition)?;
        let snapshot = gcg_deck_snapshot(state, cards);
        let active_deck = snapshot
            .deck_list
            .iter()
            .find(|deck| deck.id == snapshot.cur_deck_id && deck.is_valid)
            .or_else(|| snapshot.deck_list.iter().find(|deck| deck.is_valid));
        let (p_chars, p_cards) = match active_deck {
            Some(deck) => (deck.character_card_list.as_slice(), deck.card_list.as_slice()),
            None => (cards.starter_characters.as_slice(), cards.starter_cards.as_slice()),
        };
        let game_uid = state.gcg_next_game_uid.max(1);
        crate::gcg::GcgDuelSession::start(
            cards,
            game_uid,
            level_type,
            resolved_level,
            config_id,
            uid,
            &state.nickname,
            p_chars,
            p_cards,
        )
        .map(|(mut duel, mut packets)| {
            duel.apply_player_faces(&state.gcg_card_faces, cards);
            if let Some(brief) = packets
                .iter_mut()
                .find(|packet| packet.cmd_id == ef::GCG_GAME_BRIEF_SYNC_NOTIFY)
            {
                *brief = OutboundPacket::encode(
                    ef::GCG_GAME_BRIEF_SYNC_NOTIFY,
                    &ef::GCGGameBriefSyncNotify {
                        gcg_game_flag: false,
                        gcg_game_brief_data: Some(duel.brief_data.clone()),
                    },
                );
            }
            Some((duel, packets))
        })
    });
    let retcode = match started {
        Ok(None) => 0,
        Ok(Some((duel, packets))) => {
            state.gcg_next_game_uid = duel.game_uid.saturating_add(1);
            state.gcg_duel = Some(duel);
            out.extend(packets);
            0
        }
        Err(_) => {
            out.push(OutboundPacket::encode(
                ef::GCG_GAME_CREATE_FAIL_REASON_NOTIFY,
                &ef::GCGGameCreateFailReasonNotify { reason: 1 },
            ));
            1
        }
    };
    if is_check_reward {
        out.insert(
            0,
            OutboundPacket::encode(
                ef::GCG_START_CHALLENGE_BY_CHECK_REWARD_RSP,
                &ef::GcgStartChallengeByCheckRewardRsp {
                    config_id,
                    level_type,
                    retcode,
                    exceeded_item_type_list: Vec::new(),
                    level_id,
                    exceeded_item_list: Vec::new(),
                },
            ),
        );
    } else {
        out.insert(
            0,
            OutboundPacket::encode(
                ef::GCG_START_CHALLENGE_RSP,
                &ef::GcgStartChallengeRsp {
                    config_id,
                    level_id,
                    level_type,
                    retcode,
                },
            ),
        );
    }
    out
}

pub(crate) fn offering_interaction(
    state: &BasicFeatureState,
    scene: u32,
    req: &bf::GadgetInteractReq,
    gadgets: &cn::profile_resources::SceneGadgetsResources,
    suites: &BTreeMap<u32, u32>,
) -> Option<u32> {
    gadgets
        .gadgets
        .iter()
        .find(|row| {
            row.kind == "offering"
                && row.scene_id == scene
                && gadgets.is_primary_gadget(row)
                && ((req.gadget_entity_id != 0
                    && state.spawned_scene_gadgets.get(&(row.scene_id, row.point_id))
                        == Some(&req.gadget_entity_id))
                    || (req.gadget_id == row.gadget_id
                        && (req.gadget_config_id == 0
                            || row.config_id == 0
                            || req.gadget_config_id == row.config_id)
                        && state.sent_npc_groups.contains(&row.group_id)
                        && gadgets.offering_suite(row, suites).is_some()))
        })
        .map(|row| row.offering_id)
}

pub(crate) fn handle_packet(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    cmd_id: u16,
    body: Bytes,
) -> Option<Vec<OutboundPacket>> {
    handle_packet_with_world_level(state, ctx, cmd_id, body, || {
        cn::profile_resources::world_level_properties()
    })
}

fn handle_packet_with_world_level(
    state: &mut BasicFeatureState,
    ctx: &BasicFeatureContext<'_>,
    cmd_id: u16,
    body: Bytes,
    world_level_properties: impl FnOnce() -> Option<cn::profile_resources::WorldLevelProperties>,
) -> Option<Vec<OutboundPacket>> {
    if let Some(out) = shops::handle(state, ctx, cmd_id, body.as_ref()) {
        return Some(out);
    }
    let bh_avatar_id = state
        .show_avatar_ids
        .first()
        .copied()
        .unwrap_or(runtime_rules().traveler_girl);
    let bh_namecard_id = state
        .show_name_card_ids
        .first()
        .copied()
        .unwrap_or(runtime_rules().name_card);
    if let Some(packets) = state.beyond_hall.handle_packet(
        cmd_id,
        body.as_ref(),
        ctx.uid,
        &state.nickname,
        &state.signature,
        bh_avatar_id,
        bh_namecard_id,
    ) {
        return Some(
            packets
                .into_iter()
                .map(|(out_cmd, out_body)| OutboundPacket {
                    cmd_id: out_cmd,
                    body: out_body,
                })
                .collect(),
        );
    }
    match cmd_id {
        ef::BEYOND_SCENE_AVATAR_COSMETIC_UPDATE_NOTIFY => {
            let req = ef::BeyondSceneAvatarCosmeticUpdateNotify::decode(body).ok()?;
            let profile = cn::profile_resources::loaded();
            let allowed = profile
                .as_ref()
                .and_then(|r| r.beyond_doll.as_ref())
                .and_then(|doll| doll.expression_types.as_ref().map(|types| (doll, types)))
                .is_some_and(|(doll, types)| {
                    req.beyond_expression_info_list.iter().all(|row| {
                        if row.id == 0 {
                            return true;
                        }
                        if row.expression_type == types.emoji {
                            doll.emojis.contains_key(&row.id)
                        } else if row.expression_type == types.pose {
                            doll.poses.contains_key(&row.id)
                        } else {
                            [types.suit_pose, types.golden_pose].contains(&row.expression_type)
                                && (doll.suit_ids.contains(&row.id) || doll.poses.contains_key(&row.id))
                        }
                    })
                });
            if !state.owns_wardrobe_avatar(req.avatar_guid) || !allowed || req.encoded_len() > 4096 {
                return Some(Vec::new());
            }
            let notify = ef::ExpressionSaveNotify {
                avatar_guid: req.avatar_guid,
                player_uid: ctx.uid,
                beyond_expression_info_list: req.beyond_expression_info_list.clone(),
            };
            state.wardrobe_expressions.insert(req.avatar_guid, req);
            Some(vec![OutboundPacket::encode(ef::EXPRESSION_SAVE_NOTIFY, &notify)])
        }
        ef::BEYOND_COSTUME_EMOJI_SAVE_REQ => {
            let req = ef::BeyondCostumeEmojiSaveReq::decode(body).ok()?;
            Some(vec![OutboundPacket::encode(
                ef::BEYOND_COSTUME_EMOJI_SAVE_RSP,
                &ef::BeyondCostumeEmojiSaveRsp {
                    avatar_guid: req.avatar_guid,
                    retcode: if state.owns_wardrobe_avatar(req.avatar_guid) {
                        0
                    } else {
                        -1
                    },
                    beyond_expression_info_list: state.wardrobe_expression_list(req.avatar_guid),
                },
            )])
        }
        ef::BYD_COSTUME_TRANSFER_EFFECT_INFO_UPDATE_REQ => {
            let req = ef::BydCostumeTransferEffectInfoUpdateReq::decode(body).ok()?;
            let accepted = req.transfer_effect_id == 0
                || cn::profile_resources::loaded()
                    .and_then(|r| {
                        r.beyond_doll
                            .as_ref()
                            .map(|doll| doll.transfer_effects.contains_key(&req.transfer_effect_id))
                    })
                    .unwrap_or_default();
            if accepted {
                state.wardrobe_transfer_effect = req.transfer_effect_id;
            }
            Some(vec![OutboundPacket::encode(
                ef::BYD_COSTUME_TRANSFER_EFFECT_INFO_UPDATE_RSP,
                &ef::BydCostumeTransferEffectInfoUpdateRsp {
                    transfer_effect_id: state.wardrobe_transfer_effect,
                    retcode: if accepted { 0 } else { -1 },
                },
            )])
        }
        ef::BYD_COSTUME_LOCAL_SET_INFO_I_UPDATE_REQ => {
            let req = ef::BydCostumeLocalSetInfoIUpdateReq::decode(body).ok()?;
            let mut out = Vec::new();
            if let Some(avatar) = state.avatars.values().find(|avatar| avatar.guid == req.avatar_guid)
                && let Some(default) = avatar.avatar_costume_set.as_ref()
            {
                let index = req.byd_costume_id;
                let saved = state
                    .beyond_costume_sets
                    .get(&(req.avatar_guid, index))
                    .filter(|set| set.native_parts)
                    .and_then(|set| set.detail.clone());
                if let Some(outfit) = saved {
                    let is_trial_slot = cn::profile_resources::loaded()
                        .and_then(|r| r.beyond_doll.as_ref().map(|doll| doll.active_wardrobe_slot))
                        == Some(index);
                    if is_trial_slot {
                        state.trial_wardrobe_slots.insert(req.avatar_guid, index);
                    } else {
                        state.equipped_wardrobe_styles.insert(req.avatar_guid, index);
                        state.trial_wardrobe_slots.remove(&req.avatar_guid);
                    }
                    out.push(state.wardrobe_equip_notify(req.avatar_guid, default.style_index, outfit));
                } else if index == default.style_index {
                    state.equipped_wardrobe_styles.remove(&req.avatar_guid);
                    state.trial_wardrobe_slots.remove(&req.avatar_guid);
                    out.push(state.wardrobe_equip_notify(req.avatar_guid, default.style_index, default.clone()));
                }
            }
            let accepted = !out.is_empty();
            out.push(OutboundPacket::encode(
                ef::BYD_COSTUME_LOCAL_SET_INFO_I_UPDATE_RSP,
                &ef::BydCostumeLocalSetInfoIUpdateRsp {
                    retcode: if accepted { 0 } else { -1 },
                    config_id: req.config_id,
                    avatar_guid: req.avatar_guid,
                    byd_costume_id: req.byd_costume_id,
                },
            ));
            Some(out)
        }
        ef::BEYOND_COSTUME_SET_SAVE_REQ => {
            let req = ef::BeyondCostumeSetSaveReq::decode(body).ok()?;
            let profile = cn::profile_resources::loaded();
            let doll = profile.as_ref().and_then(|r| r.beyond_doll.as_ref());
            let mut packets = Vec::new();
            let index = doll.and_then(|doll| state.save_wardrobe(&req, doll, &mut packets));

            packets.push(OutboundPacket::encode(
                ef::BEYOND_COSTUME_SET_SAVE_RSP,
                &ef::BeyondCostumeSetSaveRsp {
                    retcode: if index.is_some() { 0 } else { -1 },
                    avatar_guid: req.avatar_guid,
                    operation: req.operation,
                    target_costume_set_index: index.unwrap_or(req.target_costume_set_index),
                    beyond_costume_id: req.beyond_costume_id,
                },
            ));
            Some(packets)
        }
        ef::BEYOND_RENAME_COSTUME_SET_REQ => {
            let req = ef::BeyondRenameCostumeSetReq::decode(body).ok()?;
            let name = sanitize_text(&req.new_costume_set_name, 256).filter(|name| !name.is_empty());
            let key = (req.avatar_guid, req.target_costume_set_index);
            let accepted = if let Some(name) = name.as_ref()
                && let Some(set) = state.beyond_costume_sets.get_mut(&key)
            {
                set.name.clone_from(name);
                true
            } else {
                false
            };
            Some(vec![OutboundPacket::encode(
                ef::BEYOND_RENAME_COSTUME_SET_RSP,
                &ef::BeyondRenameCostumeSetRsp {
                    retcode: if accepted { 0 } else { -1 },
                    avatar_guid: req.avatar_guid,
                    target_costume_set_index: req.target_costume_set_index,
                    new_costume_set_name: name.unwrap_or_default(),
                },
            )])
        }
        ef::BEYOND_DEL_COSTUME_SET_REQ => {
            let req = ef::BeyondDelCostumeSetReq::decode(body).ok()?;
            let avatar = state
                .avatars
                .values()
                .find(|avatar| avatar.guid == req.avatar_guid && avatar.avatar_costume_set.is_some());
            let owned = req.avatar_guid != 0 && avatar.is_some();
            let mut out = Vec::new();
            if owned && let Some(avatar) = avatar {
                state
                    .beyond_costume_sets
                    .remove(&(req.avatar_guid, req.target_costume_set_index));
                let index = Some(req.target_costume_set_index);
                let was_normal = state.equipped_wardrobe_styles.get(&req.avatar_guid).copied() == index;
                let was_trial = state.trial_wardrobe_slots.get(&req.avatar_guid).copied() == index;
                if was_normal {
                    state.equipped_wardrobe_styles.remove(&req.avatar_guid);
                }
                if was_trial {
                    state.trial_wardrobe_slots.remove(&req.avatar_guid);
                }
                out.push(state.wardrobe_refresh(avatar));
                if (was_trial || was_normal)
                    && let Some(default) = &avatar.avatar_costume_set
                {
                    let outfit = state.equipped_wardrobe(avatar.guid).unwrap_or_else(|| default.clone());
                    out.push(state.wardrobe_equip_notify(avatar.guid, default.style_index, outfit));
                }
            }
            out.push(OutboundPacket::encode(
                ef::BEYOND_DEL_COSTUME_SET_RSP,
                &ef::BeyondDelCostumeSetRsp {
                    retcode: if owned { 0 } else { -1 },
                    avatar_guid: req.avatar_guid,
                    target_costume_set_index: req.target_costume_set_index,
                },
            ));
            Some(out)
        }
        bf::SET_PLAYER_NAME_REQ => {
            let Ok(req) = bf::SetPlayerNameReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_PLAYER_NAME_RSP,
                    &bf::SetPlayerNameRsp {
                        retcode: -1,
                        nick_name: state.nickname.clone(),
                    },
                )]);
            };
            let Some(name) = sanitize_text(&req.nick_name, 64).filter(|s| !s.is_empty()) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_PLAYER_NAME_RSP,
                    &bf::SetPlayerNameRsp {
                        retcode: -1,
                        nick_name: state.nickname.clone(),
                    },
                )]);
            };
            state.nickname = name.clone();
            state.nickname_edited = true;
            let mut props = cn::bootstrap_properties();
            cn::overlay_world_level_properties(&mut props, state.world_level);
            Some(vec![
                OutboundPacket::encode(
                    bf::PLAYER_DATA_NOTIFY,
                    &cn::PlayerDataProbe {
                        nickname: name.clone(),
                        server_time: ctx.now_ms,
                        properties: props,
                    },
                ),
                OutboundPacket::encode(
                    bf::SET_PLAYER_NAME_RSP,
                    &bf::SetPlayerNameRsp {
                        retcode: 0,
                        nick_name: name,
                    },
                ),
            ])
        }

        bf::SET_PLAYER_SIGNATURE_REQ => {
            let Ok(req) = bf::SetPlayerSignatureReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_PLAYER_SIGNATURE_RSP,
                    &bf::SetPlayerSignatureRsp {
                        retcode: -1,
                        signature: state.signature.clone(),
                    },
                )]);
            };
            let Some(sig) = sanitize_text(&req.signature, MAX_TEXT_BYTES) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_PLAYER_SIGNATURE_RSP,
                    &bf::SetPlayerSignatureRsp {
                        retcode: -1,
                        signature: state.signature.clone(),
                    },
                )]);
            };
            state.signature = sig.clone();
            Some(vec![
                OutboundPacket::encode(
                    cn::cosmetics::SIGNATURE_NOTIFY,
                    &cn::cosmetics::SignatureNotify { signature: sig.clone() },
                ),
                OutboundPacket::encode(
                    bf::SET_PLAYER_SIGNATURE_RSP,
                    &bf::SetPlayerSignatureRsp {
                        retcode: 0,
                        signature: sig,
                    },
                ),
            ])
        }

        bf::SET_PLAYER_BIRTHDAY_REQ => {
            let Ok(req) = bf::SetPlayerBirthdayReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_PLAYER_BIRTHDAY_RSP,
                    &bf::SetPlayerBirthdayRsp {
                        birthday: None,
                        retcode: -1,
                    },
                )]);
            };
            let Some(bday) = req.birthday.filter(|b| valid_birthday(b.month, b.day)) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_PLAYER_BIRTHDAY_RSP,
                    &bf::SetPlayerBirthdayRsp {
                        birthday: state.birthday.map(|(m, d)| bf::Birthday { month: m, day: d }),
                        retcode: -1,
                    },
                )]);
            };
            state.birthday = Some((bday.month, bday.day));
            Some(vec![OutboundPacket::encode(
                bf::SET_PLAYER_BIRTHDAY_RSP,
                &bf::SetPlayerBirthdayRsp {
                    birthday: Some(bday),
                    retcode: 0,
                },
            )])
        }

        bf::GET_PLAYER_SOCIAL_DETAIL_REQ => {
            let Ok(req) = bf::GetPlayerSocialDetailReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::GET_PLAYER_SOCIAL_DETAIL_RSP,
                    &bf::GetPlayerSocialDetailRsp {
                        detail_data: None,
                        retcode: -1,
                        param: 0,
                    },
                )]);
            };
            let is_bot = req.uid == cn::chat::bot_uid();
            let watermark_uid = state.uid_watermark.as_deref().and_then(|s| s.parse::<u32>().ok());
            let is_self = req.uid == 0 || req.uid == ctx.uid || watermark_uid == Some(req.uid);
            if !is_bot && !is_self {
                return Some(vec![OutboundPacket::encode(
                    bf::GET_PLAYER_SOCIAL_DETAIL_RSP,
                    &bf::GetPlayerSocialDetailRsp {
                        detail_data: None,
                        retcode: RET_PLAYER_NOT_EXIST,
                        param: req.param,
                    },
                )]);
            }
            let detail =
                if is_bot {
                    bf::SocialDetail {
                        uid: cn::chat::bot_uid(),
                        nickname: astralia_core::domain::CHAT_BOT_NAME.to_string(),
                        level: 60,
                        avatar_id: runtime_rules().traveler_girl,
                        signature: astralia_core::domain::CHAT_BOT_SIGNATURE.to_string(),
                        birthday: Some(bf::Birthday { month: 0, day: 0 }),
                        world_level: 9,
                        online_state: 1,
                        is_friend: true,
                        is_mp_mode_available: false,
                        name_card_id: runtime_rules().name_card,
                        remark_name: state
                            .friend_remarks
                            .get(&cn::chat::bot_uid())
                            .cloned()
                            .unwrap_or_default(),
                        finish_achievement_num: cn::profile_resources::loaded()
                            .and_then(|r| r.achievements.as_ref().map(|a| a.achievements.len() as u32))
                            .filter(|&n| n > 0)
                            .unwrap_or(1200),
                        tower_floor_index: 12,
                        tower_level_index: 3,
                        is_show_avatar: true,
                        show_avatar_info_list: vec![bf::SocialShowAvatarInfo {
                            avatar_id: runtime_rules().traveler_girl,
                            level: 90,
                            costume_id: 0,
                            talent_level: 6,
                            avatar_element_type: 0,
                        }],
                        show_name_card_id_list: vec![runtime_rules().name_card],
                        profile_picture: Some(bf::ProfilePicture {
                            avatar_id: runtime_rules().traveler_girl,
                            costume_id: 0,
                            profile_picture_id: 2,
                            profile_frame_id: runtime_rules().frame,
                        }),
                        is_show_constellation_num: true,
                        tower_star_count: 36,
                        data_version: 2,
                        param: req.param,
                        use_alternate_ley_line_challenge_medal: false,
                        is_banned: false,
                    }
                } else {
                    let target_uid = if req.uid == 0 { ctx.uid } else { req.uid };
                    let name_card_id = if ctx.name_card_id != 0 {
                        ctx.name_card_id
                    } else {
                        runtime_rules().name_card
                    };
                    let profile_picture_id = if ctx.profile_picture_id != 0 {
                        ctx.profile_picture_id
                    } else {
                        2
                    };
                    let profile_frame_id =
                        if ctx.profile_frame_id != 0 && ctx.profile_frame_id != runtime_rules().base_frame {
                            ctx.profile_frame_id
                        } else {
                            runtime_rules().frame
                        };
                    let mut show_avatars: Vec<bf::SocialShowAvatarInfo> = state
                        .show_avatar_ids
                        .iter()
                        .filter_map(|id| state.avatars.get(id))
                        .map(|avatar| bf::SocialShowAvatarInfo {
                            avatar_id: avatar.avatar_id,
                            level: avatar
                                .properties
                                .get(&astralia_protocol::values::PROP_AVATAR_LEVEL)
                                .map_or(90, |level| (level.integer as u32).max(1)),
                            costume_id: state.avatar_costumes.get(&avatar.guid).copied().unwrap_or(0),
                            talent_level: u32::try_from(avatar.talents.len()).unwrap_or_default(),
                            avatar_element_type: 0,
                        })
                        .collect();
                    let effective_avatar_id = if ctx.avatar_id != 0 {
                        ctx.avatar_id
                    } else {
                        state
                            .avatars
                            .keys()
                            .next()
                            .copied()
                            .unwrap_or(runtime_rules().traveler_girl)
                    };
                    if show_avatars.is_empty() {
                        show_avatars.push(bf::SocialShowAvatarInfo {
                            avatar_id: effective_avatar_id,
                            level: 90,
                            costume_id: 0,
                            talent_level: 6,
                            avatar_element_type: 0,
                        });
                    }
                    let show_name_cards = if state.show_name_card_ids.is_empty() {
                        vec![name_card_id]
                    } else {
                        state.show_name_card_ids.clone()
                    };
                    bf::SocialDetail {
                        uid: target_uid,
                        nickname: state.nickname.clone(),
                        level: 60,
                        avatar_id: effective_avatar_id,
                        signature: state.signature.clone(),
                        birthday: Some(state.birthday.map_or(
                            bf::Birthday { month: 0, day: 0 },
                            |(month, day)| bf::Birthday { month, day },
                        )),
                        world_level: state.world_level,
                        online_state: 1,
                        is_friend: false,
                        is_mp_mode_available: true,
                        name_card_id,
                        remark_name: state.friend_remarks.get(&target_uid).cloned().unwrap_or_default(),
                        finish_achievement_num: cn::profile_resources::loaded()
                            .and_then(|r| r.achievements.as_ref().map(|a| a.achievements.len() as u32))
                            .filter(|&n| n > 0)
                            .unwrap_or(1200),
                        tower_floor_index: 12,
                        tower_level_index: 3,
                        is_show_avatar: state.is_show_avatar,
                        show_avatar_info_list: show_avatars,
                        show_name_card_id_list: show_name_cards,
                        profile_picture: Some(bf::ProfilePicture {
                            avatar_id: effective_avatar_id,
                            costume_id: 0,
                            profile_picture_id,
                            profile_frame_id,
                        }),
                        is_show_constellation_num: state.is_show_constellation_num,
                        tower_star_count: 36,
                        data_version: 2,
                        param: req.param,
                        use_alternate_ley_line_challenge_medal: false,
                        is_banned: false,
                    }
                };
            Some(vec![OutboundPacket::encode(
                bf::GET_PLAYER_SOCIAL_DETAIL_RSP,
                &bf::GetPlayerSocialDetailRsp {
                    detail_data: Some(detail),
                    retcode: 0,
                    param: req.param,
                },
            )])
        }

        bf::UPDATE_PLAYER_SHOW_AVATAR_LIST_REQ => {
            let Ok(req) = bf::UpdatePlayerShowAvatarListReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::UPDATE_PLAYER_SHOW_AVATAR_LIST_RSP,
                    &bf::UpdatePlayerShowAvatarListRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let list: Vec<u32> = req.show_avatar_id_list.into_iter().take(MAX_SHOW_AVATARS).collect();
            state.is_show_avatar = req.is_show_avatar;
            state.is_show_constellation_num = req.is_show_constellation_num;
            state.show_avatar_ids = list.clone();
            Some(vec![OutboundPacket::encode(
                bf::UPDATE_PLAYER_SHOW_AVATAR_LIST_RSP,
                &bf::UpdatePlayerShowAvatarListRsp {
                    is_show_avatar: state.is_show_avatar,
                    is_show_constellation_num: state.is_show_constellation_num,
                    show_avatar_id_list: list,
                    retcode: 0,
                },
            )])
        }

        bf::UPDATE_PLAYER_SHOW_NAMECARD_LIST_REQ => {
            let Ok(req) = bf::UpdatePlayerShowNameCardListReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::UPDATE_PLAYER_SHOW_NAMECARD_LIST_RSP,
                    &bf::UpdatePlayerShowNameCardListRsp {
                        show_name_card_id_list: state.show_name_card_ids.clone(),
                        retcode: -1,
                    },
                )]);
            };
            let list: Vec<u32> = req
                .show_name_card_id_list
                .into_iter()
                .take(MAX_SHOW_NAMECARDS)
                .collect();
            state.show_name_card_ids = list.clone();
            Some(vec![OutboundPacket::encode(
                bf::UPDATE_PLAYER_SHOW_NAMECARD_LIST_RSP,
                &bf::UpdatePlayerShowNameCardListRsp {
                    show_name_card_id_list: list,
                    retcode: 0,
                },
            )])
        }

        bf::SET_FRIEND_REMARK_NAME_REQ => {
            let Ok(req) = bf::SetFriendRemarkNameReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_FRIEND_REMARK_NAME_RSP,
                    &bf::SetFriendRemarkNameRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let Some(remark) = sanitize_text(&req.remark_name, 64) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_FRIEND_REMARK_NAME_RSP,
                    &bf::SetFriendRemarkNameRsp {
                        retcode: -1,
                        uid: req.uid,
                        ..Default::default()
                    },
                )]);
            };
            let cleared = remark.is_empty();
            if cleared {
                state.friend_remarks.remove(&req.uid);
            } else if state.friend_remarks.len() < 128 || state.friend_remarks.contains_key(&req.uid) {
                state.friend_remarks.insert(req.uid, remark.clone());
            }
            Some(vec![OutboundPacket::encode(
                bf::SET_FRIEND_REMARK_NAME_RSP,
                &bf::SetFriendRemarkNameRsp {
                    retcode: 0,
                    remark_name: remark,
                    is_clear_remark: cleared,
                    uid: req.uid,
                },
            )])
        }

        bf::GET_FRIEND_SHOW_AVATAR_INFO_REQ => {
            let Ok(req) = bf::GetFriendShowAvatarInfoReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::GET_FRIEND_SHOW_AVATAR_INFO_RSP,
                    &bf::GetFriendShowAvatarInfoRsp {
                        retcode: -1,
                        uid: 0,
                        avatars: Vec::new(),
                    },
                )]);
            };
            let uid = if req.uid == 0 { ctx.uid } else { req.uid };
            let showcase = |avatar: &cn::AvatarProbe| bf::ShowAvatarInfo {
                avatar_id: avatar.avatar_id,
                guid: avatar.guid,
                properties: avatar.properties.clone(),
                talents: avatar.talents.clone(),
                fight_properties: avatar.fight_properties.clone(),
                skill_depot: avatar.skill_depot,
                inherent: avatar.inherent.clone(),
                skill_levels: avatar.skill_levels.clone(),
                extra_levels: avatar.extra_levels.clone(),
                special: avatar.special.clone(),
            };
            let avatars = if uid == ctx.uid {
                state
                    .show_avatar_ids
                    .iter()
                    .filter_map(|id| state.avatars.get(id))
                    .map(showcase)
                    .collect()
            } else if uid == cn::chat::bot_uid() {
                cn::avatar_bootstrap(uid).avatars.iter().take(1).map(showcase).collect()
            } else {
                Vec::new()
            };
            Some(vec![OutboundPacket::encode(
                bf::GET_FRIEND_SHOW_AVATAR_INFO_RSP,
                &bf::GetFriendShowAvatarInfoRsp {
                    retcode: if uid == ctx.uid || uid == cn::chat::bot_uid() {
                        0
                    } else {
                        RET_PLAYER_NOT_EXIST
                    },
                    uid,
                    avatars,
                },
            )])
        }

        bf::MARK_MAP_REQ => {
            let Ok(req) = bf::MarkMapReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::MARK_MAP_RSP,
                    &bf::MarkMapRsp {
                        mark_list: state.map_marks.clone(),
                        retcode: -1,
                    },
                )]);
            };
            let normalize = |mark: Option<bf::MapMarkPoint>| {
                mark.and_then(|mut mark| {
                    if mark.scene_id == 0 {
                        mark.scene_id = ctx.scene_id;
                    }
                    (mark.scene_id != 0
                        && mark.name.len() <= MAX_TEXT_BYTES
                        && mark
                            .pos
                            .as_ref()
                            .is_some_and(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite()))
                    .then_some(mark)
                })
            };
            let mark = normalize(req.mark);
            let old_mark = normalize(req.old_mark);
            let mark = mark.as_ref().and_then(core_pin);
            let old_mark = old_mark.as_ref().and_then(core_pin);
            let edit = match req.op {
                0 => mark.or(old_mark).map(PinEdit::Add),
                1 => mark.map(|pin| PinEdit::Replace {
                    previous: old_mark.unwrap_or_else(|| pin.clone()),
                    pin,
                }),
                2 => mark.or(old_mark).map(PinEdit::Remove),
                _ => None,
            };
            let success = req.op == 3
                || edit.is_some_and(|edit| {
                    let mut pins = state.map_marks.iter().filter_map(core_pin).collect();
                    if map_pins::edit(&mut pins, edit) {
                        state.map_marks = pins.into_iter().map(wire_pin).collect();
                        true
                    } else {
                        false
                    }
                });
            let response = OutboundPacket::encode(
                bf::MARK_MAP_RSP,
                &bf::MarkMapRsp {
                    mark_list: state.map_marks.clone(),
                    retcode: i32::from(!success),
                },
            );
            let mut out = vec![response];
            if success && req.op != 3 {
                out.push(OutboundPacket::encode(
                    bf::ALL_MARK_POINT_NOTIFY,
                    &bf::AllMarkPointNotify {
                        mark_list: state.map_marks.clone(),
                    },
                ));
            }
            Some(out)
        }

        bf::SET_OPEN_STATE_REQ => {
            let Ok(req) = bf::SetOpenStateReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_OPEN_STATE_RSP,
                    &bf::SetOpenStateRsp {
                        key: 0,
                        value: 0,
                        retcode: -1,
                    },
                )]);
            };
            if state.open_states.len() < 1024 || state.open_states.contains_key(&req.key) {
                state.open_states.insert(req.key, req.value);
            }
            let mut changed = HashMap::new();
            changed.insert(req.key, req.value);
            Some(vec![
                OutboundPacket::encode(
                    bf::OPEN_STATE_CHANGE_NOTIFY,
                    &bf::OpenStateChangeNotify {
                        open_state_map: changed,
                    },
                ),
                OutboundPacket::encode(
                    bf::SET_OPEN_STATE_RSP,
                    &bf::SetOpenStateRsp {
                        key: req.key,
                        value: req.value,
                        retcode: 0,
                    },
                ),
            ])
        }

        bf::GET_DAILY_DUNGEON_ENTRY_INFO_REQ => {
            let req = bf::GetDailyDungeonEntryInfoReq::decode(body);
            let scene = req
                .as_ref()
                .ok()
                .map(|req| req.scene_id)
                .filter(|scene| *scene != 0)
                .unwrap_or(ctx.scene_id);
            let entries = if req.is_ok() {
                cn::maps::daily_dungeons(scene)
            } else {
                Vec::new()
            };
            Some(vec![OutboundPacket::encode(
                bf::GET_DAILY_DUNGEON_ENTRY_INFO_RSP,
                &bf::GetDailyDungeonEntryInfoRsp {
                    retcode: if req.is_ok() { 0 } else { -1 },
                    daily_dungeon_info_list: entries,
                },
            )])
        }

        bf::GET_ALL_SCENE_GALLERY_INFO_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_ALL_SCENE_GALLERY_INFO_RSP,
            &bf::GetAllSceneGalleryInfoRsp { retcode: 0 },
        )]),

        bf::AVATAR_WEAR_FLYCLOAK_REQ => {
            let Ok(req) = bf::AvatarWearFlycloakReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::AVATAR_WEAR_FLYCLOAK_RSP,
                    &bf::AvatarWearFlycloakRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let guids: Vec<u64> = req.avatar_guid_list.into_iter().take(256).collect();
            for &guid in &guids {
                if state.avatar_flycloaks.len() < 512 || state.avatar_flycloaks.contains_key(&guid) {
                    state.avatar_flycloaks.insert(guid, req.flycloak_id);
                }
            }
            Some(vec![
                OutboundPacket::encode(
                    bf::AVATAR_FLYCLOAK_CHANGE_NOTIFY,
                    &bf::AvatarFlycloakChangeNotify {
                        avatar_guid_list: guids.clone(),
                        flycloak_id: req.flycloak_id,
                    },
                ),
                OutboundPacket::encode(
                    bf::AVATAR_WEAR_FLYCLOAK_RSP,
                    &bf::AvatarWearFlycloakRsp {
                        fail_avatar_guid_list: Vec::new(),
                        flycloak_id: req.flycloak_id,
                        avatar_guid_list: guids,
                        retcode: 0,
                    },
                ),
            ])
        }

        bf::AVATAR_CHANGE_COSTUME_REQ => {
            let Ok(req) = bf::AvatarChangeCostumeReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::AVATAR_CHANGE_COSTUME_RSP,
                    &bf::AvatarChangeCostumeRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            if req.costume_id == 0 {
                state.avatar_costumes.remove(&req.avatar_guid);
            } else if state.avatar_costumes.len() < 512 || state.avatar_costumes.contains_key(&req.avatar_guid) {
                state.avatar_costumes.insert(req.avatar_guid, req.costume_id);
            }
            Some(vec![OutboundPacket::encode(
                bf::AVATAR_CHANGE_COSTUME_RSP,
                &bf::AvatarChangeCostumeRsp {
                    costume_id: req.costume_id,
                    avatar_guid: req.avatar_guid,
                    retcode: 0,
                },
            )])
        }

        bf::CHANGE_TEAM_NAME_REQ => {
            let Ok(req) = bf::ChangeTeamNameReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::CHANGE_TEAM_NAME_RSP,
                    &bf::ChangeTeamNameRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let Some(team_id) = u32::try_from(req.team_id).ok().filter(|&id| id > 0) else {
                return Some(vec![OutboundPacket::encode(
                    bf::CHANGE_TEAM_NAME_RSP,
                    &bf::ChangeTeamNameRsp {
                        team_id: req.team_id,
                        retcode: -1,
                        team_name: String::new(),
                    },
                )]);
            };
            let Some(name) = sanitize_text(&req.team_name, 64) else {
                return Some(vec![OutboundPacket::encode(
                    bf::CHANGE_TEAM_NAME_RSP,
                    &bf::ChangeTeamNameRsp {
                        team_id: req.team_id,
                        retcode: -1,
                        team_name: String::new(),
                    },
                )]);
            };
            let Some(team) = state.teams.get_mut(&team_id) else {
                return Some(vec![OutboundPacket::encode(
                    bf::CHANGE_TEAM_NAME_RSP,
                    &bf::ChangeTeamNameRsp {
                        team_id: req.team_id,
                        retcode: -1,
                        team_name: name,
                    },
                )]);
            };
            team.name.clone_from(&name);
            state.team_names.insert(team_id, name.clone());
            Some(vec![
                OutboundPacket::encode(
                    bf::AVATAR_TEAM_UPDATE_NOTIFY,
                    &bf::AvatarTeamUpdateNotify {
                        avatar_team_map: HashMap::from([(team_id, team.clone())]),
                        temp_avatar_guid_list: Vec::new(),
                    },
                ),
                OutboundPacket::encode(
                    bf::CHANGE_TEAM_NAME_RSP,
                    &bf::ChangeTeamNameRsp {
                        team_id: req.team_id,
                        retcode: 0,
                        team_name: name,
                    },
                ),
            ])
        }

        bf::DEL_BACKUP_AVATAR_TEAM_REQ => {
            let Ok(req) = bf::DelBackupAvatarTeamReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::DEL_BACKUP_AVATAR_TEAM_RSP,
                    &bf::DelBackupAvatarTeamRsp {
                        backup_avatar_team_id: 0,
                        retcode: -1,
                    },
                )]);
            };
            state.team_names.remove(&req.backup_avatar_team_id);
            if state.deleted_backup_teams.len() < 64 {
                state.deleted_backup_teams.insert(req.backup_avatar_team_id);
            }
            Some(vec![OutboundPacket::encode(
                bf::DEL_BACKUP_AVATAR_TEAM_RSP,
                &bf::DelBackupAvatarTeamRsp {
                    backup_avatar_team_id: req.backup_avatar_team_id,
                    retcode: 0,
                },
            )])
        }

        bf::AVATAR_SKILL_UPGRADE_REQ => {
            let Ok(req) = bf::AvatarSkillUpgradeReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::AVATAR_SKILL_UPGRADE_RSP,
                    &bf::AvatarSkillUpgradeRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let cur_level = req.old_level.saturating_add(1).min(15);
            if state.skill_levels.len() < 1024
                || state.skill_levels.contains_key(&(req.avatar_guid, req.avatar_skill_id))
            {
                state
                    .skill_levels
                    .insert((req.avatar_guid, req.avatar_skill_id), cur_level);
            }
            let entity_id = ctx.avatar_entities.get(&req.avatar_guid).copied().unwrap_or(0);
            Some(vec![
                OutboundPacket::encode(
                    bf::AVATAR_SKILL_CHANGE_NOTIFY,
                    &bf::AvatarSkillChangeNotify {
                        old_level: req.old_level,
                        avatar_skill_id: req.avatar_skill_id,
                        avatar_guid: req.avatar_guid,
                        skill_depot_id: 0,
                        cur_level,
                        entity_id,
                    },
                ),
                OutboundPacket::encode(
                    bf::AVATAR_SKILL_UPGRADE_RSP,
                    &bf::AvatarSkillUpgradeRsp {
                        cur_level,
                        old_level: req.old_level,
                        retcode: 0,
                        avatar_skill_id: req.avatar_skill_id,
                        avatar_guid: req.avatar_guid,
                    },
                ),
            ])
        }

        bf::SET_EQUIP_LOCK_STATE_REQ => {
            let Ok(req) = bf::SetEquipLockStateReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_EQUIP_LOCK_STATE_RSP,
                    &bf::SetEquipLockStateRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let (accepted, mut out) = change_equipment_locks(state, ctx, &[req.target_equip_guid], req.is_locked);
            out.push(OutboundPacket::encode(
                bf::SET_EQUIP_LOCK_STATE_RSP,
                &bf::SetEquipLockStateRsp {
                    target_equip_guid: req.target_equip_guid,
                    is_locked: state.is_equip_locked(req.target_equip_guid),
                    retcode: i32::from(!accepted),
                },
            ));
            Some(out)
        }

        bf::SET_EQUIP_LOCK_STATE_BATCH_REQ => {
            let req = bf::SetEquipLockStateBatchReq::decode(body).unwrap_or_default();
            let (accepted, mut out) = change_equipment_locks(state, ctx, &req.equip_guid_list, req.is_locked);
            out.push(OutboundPacket::encode(
                bf::SET_EQUIP_LOCK_STATE_BATCH_RSP,
                &bf::SetEquipLockStateBatchRsp {
                    retcode: i32::from(!accepted),
                    is_locked: req.is_locked,
                },
            ));
            Some(out)
        }

        bf::GET_WIDGET_SLOT_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_WIDGET_SLOT_RSP,
            &bf::GetWidgetSlotRsp {
                slot_list: state.widget_slots.values().cloned().collect(),
                retcode: 0,
            },
        )]),

        bf::SET_WIDGET_SLOT_REQ => {
            let Ok(req) = bf::SetWidgetSlotReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_WIDGET_SLOT_RSP,
                    &bf::SetWidgetSlotRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let widget_meta =
                cn::profile_resources::loaded().and_then(|res| res.widgets.get(&req.material_id).cloned());
            let mut tags: Vec<i32> = if req.tag_list.is_empty() {
                if widget_meta.as_ref().is_some_and(|w| w.fly_attach) {
                    vec![1]
                } else {
                    vec![0]
                }
            } else {
                req.tag_list
            };
            tags.sort_unstable();
            tags.dedup();
            let stale_detach = req.op == 1
                && req.material_id != 0
                && tags.iter().any(|tag| {
                    state
                        .widget_slots
                        .get(tag)
                        .is_some_and(|slot| slot.material_id != req.material_id)
                });
            if tags.iter().any(|tag| !matches!(tag, 0 | 1))
                || !matches!(req.op, 0 | 1)
                || (req.op == 0 && !owns_material(ctx, req.material_id))
                || stale_detach
            {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_WIDGET_SLOT_RSP,
                    &bf::SetWidgetSlotRsp {
                        retcode: 1,
                        op: req.op,
                        tag_list: tags,
                        material_id: req.material_id,
                    },
                )]);
            }
            let mut out = Vec::with_capacity(tags.len() + 4);
            for &tag in &tags {
                let slot = if req.op == 0 {
                    let data = bf::WidgetSlotData {
                        tag,
                        material_id: req.material_id,
                        is_active: true,
                        cd_over_time: 0,
                    };
                    if let Some(mut previous) = state.widget_slots.insert(tag, data.clone())
                        && previous.material_id != data.material_id
                    {
                        previous.is_active = false;
                        out.push(OutboundPacket::encode(
                            bf::WIDGET_SLOT_CHANGE_NOTIFY,
                            &bf::WidgetSlotChangeNotify {
                                slot: Some(previous),
                                op: 1,
                            },
                        ));
                    }
                    if tag == 1
                        && let Some(w) = cn::profile_resources::loaded()
                            .and_then(|res| res.widgets.get(&req.material_id).cloned())
                        && w.fly_attach
                        && (w.ability_hash != 0 || w.follow_gadget_id != 0)
                    {
                        spawn_follow_widget(
                            state,
                            ctx,
                            req.material_id,
                            w.follow_gadget_id,
                            w.ability_hash,
                            &w.ability_name,
                            &mut out,
                        );
                    }
                    data
                } else {
                    let Some(mut removed) = state.widget_slots.remove(&tag) else {
                        continue;
                    };
                    if tag == 1 {
                        despawn_follow_widget(state, ctx.uid, &mut out);
                    }
                    removed.is_active = false;
                    removed
                };
                out.push(OutboundPacket::encode(
                    bf::WIDGET_SLOT_CHANGE_NOTIFY,
                    &bf::WidgetSlotChangeNotify {
                        slot: Some(slot),
                        op: req.op,
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::WIDGET_ACTIVE_CHANGE_NOTIFY,
                &bf::WidgetActiveChangeNotify {
                    widget_data_list: state.widget_slots.values().cloned().collect(),
                },
            ));
            out.push(OutboundPacket::encode(
                bf::SET_WIDGET_SLOT_RSP,
                &bf::SetWidgetSlotRsp {
                    retcode: 0,
                    op: req.op,
                    tag_list: tags,
                    material_id: req.material_id,
                },
            ));
            Some(out)
        }

        bf::QUICK_USE_WIDGET_REQ => {
            let Ok(req) = bf::QuickUseWidgetReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::QUICK_USE_WIDGET_RSP,
                    &bf::QuickUseWidgetRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let fallback_slot = || {
                state
                    .widget_slots
                    .get(&0)
                    .or_else(|| state.widget_slots.get(&1))
                    .map_or(0, |slot| slot.material_id)
            };
            let material_id = if req.quick_id == 0 {
                fallback_slot()
            } else {
                state
                    .widget_quick_slots
                    .get(req.quick_id as usize - 1)
                    .copied()
                    .filter(|&id| id != 0)
                    .unwrap_or_else(fallback_slot)
            };
            if material_id == 0 {
                return Some(vec![OutboundPacket::encode(
                    bf::QUICK_USE_WIDGET_RSP,
                    &bf::QuickUseWidgetRsp {
                        quick_id: req.quick_id,
                        material_id: 0,
                        retcode: RET_WIDGET_NOT_SET_QUICK_USE,
                    },
                )]);
            }
            let mut out = Vec::new();
            if let Some(widget) =
                cn::profile_resources::loaded().and_then(|res| res.widgets.get(&material_id).cloned())
            {
                let loc = req
                    .location_info
                    .as_ref()
                    .or_else(|| req.creator_info.as_ref().and_then(|c| c.location_info.as_ref()));
                let pos = loc.and_then(|l| l.pos.as_ref());
                let rot = loc.and_then(|l| l.rot.as_ref());
                if widget.is_anchor_point {
                    place_anchor_point(
                        state,
                        ctx,
                        material_id,
                        widget.gadget_id,
                        widget.lasting_time,
                        pos,
                        rot,
                        &mut out,
                    );
                } else if widget.fly_attach && (widget.ability_hash != 0 || widget.follow_gadget_id != 0) {
                    if state.active_follow_widget_entity.is_some_and(|(m, _)| m == material_id) {
                        despawn_follow_widget(state, ctx.uid, &mut out);
                    } else {
                        spawn_follow_widget(
                            state,
                            ctx,
                            material_id,
                            widget.follow_gadget_id,
                            widget.ability_hash,
                            &widget.ability_name,
                            &mut out,
                        );
                    }
                } else if widget.gadget_id != 0 {
                    let _ = spawn_widget_gadget(
                        state,
                        ctx,
                        material_id,
                        widget.gadget_id,
                        widget.retract_and_create,
                        pos,
                        rot,
                        &mut out,
                    );
                }
            }
            out.push(OutboundPacket::encode(
                bf::QUICK_USE_WIDGET_RSP,
                &bf::QuickUseWidgetRsp {
                    quick_id: req.quick_id,
                    material_id,
                    retcode: 0,
                },
            ));
            Some(out)
        }

        bf::GET_WIDGET_QUICK_SLOT_LIST_REQ => {
            let mut list = state.widget_quick_slots.clone();
            if list.len() < WIDGET_QUICK_SLOTS {
                list.resize(WIDGET_QUICK_SLOTS, 0);
            }
            Some(vec![OutboundPacket::encode(
                bf::GET_WIDGET_QUICK_SLOT_LIST_RSP,
                &bf::GetWidgetQuickSlotListRsp {
                    retcode: 0,
                    material_id_list: list,
                    current_slot_num: WIDGET_QUICK_SLOTS as u32,
                },
            )])
        }

        bf::SET_WIDGET_QUICK_SLOT_LIST_REQ => {
            let accepted = if let Ok(req) = bf::SetWidgetQuickSlotListReq::decode(body)
                && req.current_slot_num <= WIDGET_QUICK_SLOTS as u32
                && req.material_id_list.len() <= WIDGET_QUICK_SLOTS
                && req
                    .material_id_list
                    .iter()
                    .all(|id| *id == 0 || owns_material(ctx, *id))
            {
                let mut list = req.material_id_list;
                if list.len() < WIDGET_QUICK_SLOTS {
                    list.resize(WIDGET_QUICK_SLOTS, 0);
                }
                state.widget_quick_slots = list;
                true
            } else {
                false
            };
            Some(vec![OutboundPacket::encode(
                bf::SET_WIDGET_QUICK_SLOT_LIST_RSP,
                &bf::SetWidgetQuickSlotListRsp {
                    retcode: i32::from(!accepted),
                    material_id_list: state.widget_quick_slots.clone(),
                    current_slot_num: WIDGET_QUICK_SLOTS as u32,
                },
            )])
        }

        bf::GET_CHAT_EMOJI_COLLECTION_REQ => {
            let mut emojis = state.chat_emojis.clone();
            if let Some(res) = cn::profile_resources::loaded()
                && let Some(compiled) = &res.emojis
            {
                if emojis.id_list.is_empty() {
                    emojis.id_list = compiled.ids.iter().copied().take(MAX_CHAT_EMOJIS).collect();
                } else {
                    let existing: BTreeSet<u32> = emojis.id_list.iter().copied().collect();
                    for &id in &compiled.ids {
                        if !existing.contains(&id) && emojis.id_list.len() < MAX_CHAT_EMOJIS {
                            emojis.id_list.push(id);
                        }
                    }
                }
                if emojis.secondary_id_list.is_empty() {
                    emojis.secondary_id_list = compiled.set_ids.iter().copied().take(MAX_CHAT_EMOJIS).collect();
                }
            }
            Some(vec![OutboundPacket::encode(
                bf::GET_CHAT_EMOJI_COLLECTION_RSP,
                &bf::GetChatEmojiCollectionRsp {
                    chat_emoji_collection_data: Some(emojis),
                    retcode: 0,
                },
            )])
        }

        bf::SET_CHAT_EMOJI_COLLECTION_REQ => {
            if let Ok(req) = bf::SetChatEmojiCollectionReq::decode(body)
                && let Some(data) = req.chat_emoji_collection_data
            {
                state.chat_emojis = bf::ChatEmojiCollectionData {
                    id_list: data.id_list.into_iter().take(MAX_CHAT_EMOJIS).collect(),
                    secondary_id_list: data.secondary_id_list.into_iter().take(MAX_CHAT_EMOJIS).collect(),
                };
            }
            Some(vec![OutboundPacket::encode(
                bf::GET_CHAT_EMOJI_COLLECTION_RSP,
                &bf::GetChatEmojiCollectionRsp {
                    chat_emoji_collection_data: Some(state.chat_emojis.clone()),
                    retcode: 0,
                },
            )])
        }

        bf::FORGE_GET_QUEUE_DATA_REQ => {
            let now_s = (ctx.now_ms / 1000) as u32;
            advance_forge_queues(state, now_s);
            let queue_map: HashMap<u32, bf::ForgeQueueData> = state
                .forge_queues
                .iter()
                .map(|(&id, data)| (id, data.clone()))
                .collect();
            Some(vec![
                OutboundPacket::encode(
                    bf::FORGE_QUEUE_DATA_NOTIFY,
                    &bf::ForgeQueueDataNotify {
                        removed_forge_queue_list: Vec::new(),
                        forge_queue_map: queue_map.clone(),
                    },
                ),
                OutboundPacket::encode(
                    bf::FORGE_GET_QUEUE_DATA_RSP,
                    &bf::ForgeGetQueueDataRsp {
                        retcode: 0,
                        max_queue_num: 4,
                        forge_queue_map: queue_map,
                    },
                ),
            ])
        }

        bf::GET_ACTIVITY_INFO_REQ => {
            let _ = bf::GetActivityInfoReq::decode(body);
            Some(vec![OutboundPacket::encode(
                bf::GET_ACTIVITY_INFO_RSP,
                &bf::GetActivityInfoRsp { retcode: 0 },
            )])
        }

        bf::AVATAR_FETTER_LEVEL_REWARD_REQ => {
            let Ok(req) = bf::AvatarFetterLevelRewardReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::AVATAR_FETTER_LEVEL_REWARD_RSP,
                    &bf::AvatarFetterLevelRewardRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            if state.claimed_fetter_rewards.len() < 1024 {
                state.claimed_fetter_rewards.insert((req.avatar_guid, req.fetter_level));
            }
            let avatar_id = state
                .avatars
                .values()
                .find(|a| a.guid == req.avatar_guid)
                .map(|a| a.avatar_id)
                .unwrap_or_else(|| {
                    let lo = req.avatar_guid as u32;
                    if (10_000_000..=11_000_000).contains(&lo) {
                        lo
                    } else {
                        ctx.avatar_id
                    }
                });
            let reward_id = cn::profile_resources::loaded()
                .and_then(|res| res.fetter_rewards.get(&avatar_id).map(|r| r.reward_id))
                .unwrap_or(0);
            let reward_id_list = if reward_id > 0 { vec![reward_id] } else { Vec::new() };
            let mut rewarded_levels: Vec<u32> = state
                .claimed_fetter_rewards
                .iter()
                .filter_map(|&(g, lvl)| (g == req.avatar_guid).then_some(lvl))
                .collect();
            rewarded_levels.sort_unstable();
            rewarded_levels.dedup();
            let mut fetter_info = cn::AvatarFetterInfo::for_avatar(avatar_id);
            fetter_info.rewarded_fetter_level_list = rewarded_levels;
            let mut fetter_info_map = HashMap::new();
            fetter_info_map.insert(req.avatar_guid, fetter_info);
            Some(vec![
                OutboundPacket::encode(
                    bf::AVATAR_FETTER_LEVEL_REWARD_RSP,
                    &bf::AvatarFetterLevelRewardRsp {
                        reward_id,
                        fetter_level: req.fetter_level,
                        retcode: 0,
                        avatar_guid: req.avatar_guid,
                        reward_id_list,
                    },
                ),
                OutboundPacket::encode(
                    bf::AVATAR_FETTER_DATA_NOTIFY,
                    &bf::AvatarFetterDataNotify { fetter_info_map },
                ),
            ])
        }

        bf::TAKE_PLAYER_LEVEL_REWARD_REQ => {
            let Ok(req) = bf::TakePlayerLevelRewardReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::TAKE_PLAYER_LEVEL_REWARD_RSP,
                    &bf::TakePlayerLevelRewardRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            if state.claimed_level_rewards.len() < 128 {
                state.claimed_level_rewards.insert(req.level);
            }
            Some(vec![OutboundPacket::encode(
                bf::TAKE_PLAYER_LEVEL_REWARD_RSP,
                &bf::TakePlayerLevelRewardRsp {
                    retcode: 0,
                    level: req.level,
                    reward_id: 0,
                },
            )])
        }

        bf::ACHIEVEMENT_ID_LIST_REQ => {
            let ids = bf::AchievementIdListReq::decode(body)
                .map(|r| r.id_list)
                .unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TAKE_ACHIEVEMENT_REWARD_RSP,
                &bf::TakeAchievementRewardRsp {
                    retcode: 0,
                    id_list: ids,
                },
            )])
        }

        bf::ACHIEVEMENT_REQ => {
            let ids = bf::AchievementReq::decode(body).map(|r| r.id_list).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TAKE_ACHIEVEMENT_GOAL_REWARD_RSP,
                &bf::TakeAchievementGoalRewardRsp {
                    retcode: 0,
                    id_list: ids,
                },
            )])
        }

        bf::VIEW_CODEX_REQ => {
            let type_data_list = bf::ViewCodexReq::decode(body)
                .map(|r| r.type_data_list)
                .unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::VIEW_CODEX_RSP,
                &bf::ViewCodexRsp {
                    codex_entry_id_list: Vec::new(),
                    retcode: 0,
                    codex_config_id_list: Vec::new(),
                    type_data_list,
                    recent_viewed_pushtips_list: Vec::new(),
                },
            )])
        }

        bf::QUERY_CODEX_MONSTER_BE_KILLED_NUM_REQ => {
            let codex_id_list = bf::QueryCodexMonsterBeKilledNumReq::decode(body)
                .map(|r| r.codex_id_list)
                .unwrap_or_default();
            let counts = vec![1u32; codex_id_list.len()];
            Some(vec![OutboundPacket::encode(
                bf::QUERY_CODEX_MONSTER_BE_KILLED_NUM_RSP,
                &bf::QueryCodexMonsterBeKilledNumRsp {
                    retcode: 0,
                    query_entry_id_list: counts.clone(),
                    query_config_id_list: counts,
                    codex_id_list,
                },
            )])
        }

        bf::PUSH_TIPS_READ_FINISH_REQ => {
            let push_tips_id = bf::PushTipsReadFinishReq::decode(body)
                .map(|r| r.push_tips_id)
                .unwrap_or(0);
            if push_tips_id > 0 {
                state.read_push_tips.insert(push_tips_id);
            }
            let mut out = Vec::new();
            if push_tips_id > 0 {
                out.push(OutboundPacket::encode(
                    bf::PUSH_TIPS_CHANGE_NOTIFY,
                    &bf::PushTipsChangeNotify {
                        repeated_push_tips_id_list: Vec::new(),
                        push_tips_list: vec![bf::PushTipsDataEntry { state: 3, push_tips_id }],
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::PUSH_TIPS_READ_FINISH_RSP,
                &bf::PushTipsReadFinishRsp {
                    retcode: 0,
                    push_tips_id,
                },
            ));
            Some(out)
        }

        bf::GAME_PUSH_REQ => {
            let push_tips_id = bf::GamePushReq::decode(body).map(|r| r.push_tips_id).unwrap_or(0);
            let resources = cn::profile_resources::loaded();
            let codex = resources.as_ref().and_then(|resources| resources.codex.as_ref());
            let known = codex.is_some_and(|codex| codex.push_tip_ids.binary_search(&push_tips_id).is_ok());
            let finished = state.read_push_tips.contains(&push_tips_id)
                || codex.is_some_and(|codex| codex.auto_finish_push_tips.binary_search(&push_tips_id).is_ok());
            if known && finished {
                Some(vec![OutboundPacket::encode(
                    bf::PUSH_TIPS_CHANGE_NOTIFY,
                    &bf::PushTipsChangeNotify {
                        repeated_push_tips_id_list: Vec::new(),
                        push_tips_list: vec![bf::PushTipsDataEntry { state: 3, push_tips_id }],
                    },
                )])
            } else if known && state.shown_push_tips.insert(push_tips_id) {
                Some(vec![OutboundPacket::encode(
                    bf::PUSH_TIPS_CHANGE_NOTIFY,
                    &bf::PushTipsChangeNotify {
                        repeated_push_tips_id_list: vec![push_tips_id],
                        push_tips_list: vec![bf::PushTipsDataEntry { state: 1, push_tips_id }],
                    },
                )])
            } else {
                Some(Vec::new())
            }
        }

        bf::USE_WIDGET_CREATE_GADGET_REQ => {
            let Ok(req) = bf::UseWidgetCreateGadgetReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::USE_WIDGET_CREATE_GADGET_RSP,
                    &bf::UseWidgetCreateGadgetRsp {
                        retcode: -1,
                        material_id: 0,
                    },
                )]);
            };
            let widget = cn::profile_resources::loaded()
                .and_then(|res| res.widgets.get(&req.material_id).cloned())
                .filter(|w| w.gadget_id != 0);
            let Some(widget) = widget else {
                return Some(vec![OutboundPacket::encode(
                    bf::USE_WIDGET_CREATE_GADGET_RSP,
                    &bf::UseWidgetCreateGadgetRsp {
                        retcode: RET_NOT_SUPPORT_ITEM,
                        material_id: req.material_id,
                    },
                )]);
            };
            let mut out = Vec::new();
            if widget.is_anchor_point {
                place_anchor_point(
                    state,
                    ctx,
                    req.material_id,
                    widget.gadget_id,
                    widget.lasting_time,
                    req.pos.as_ref(),
                    req.rot.as_ref(),
                    &mut out,
                );
            } else {
                let _ = spawn_widget_gadget(
                    state,
                    ctx,
                    req.material_id,
                    widget.gadget_id,
                    widget.retract_and_create,
                    req.pos.as_ref(),
                    req.rot.as_ref(),
                    &mut out,
                );
            }
            out.push(OutboundPacket::encode(
                bf::USE_WIDGET_CREATE_GADGET_RSP,
                &bf::UseWidgetCreateGadgetRsp {
                    retcode: 0,
                    material_id: req.material_id,
                },
            ));
            Some(out)
        }

        bf::USE_WIDGET_RETRACT_GADGET_REQ => {
            let Ok(req) = bf::UseWidgetRetractGadgetReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::USE_WIDGET_RETRACT_GADGET_RSP,
                    &bf::UseWidgetRetractGadgetRsp {
                        entity_id: 0,
                        retcode: -1,
                    },
                )]);
            };
            let mut out = Vec::new();
            if state.placed_widget_gadgets.remove(&req.entity_id).is_some() {
                out.push(OutboundPacket::encode(
                    cn::ENTITY_DISAPPEAR_NOTIFY,
                    &cn::EntityDisappear {
                        vision: 2,
                        param: 0,
                        entities: vec![req.entity_id],
                    },
                ));
                out.push(OutboundPacket::encode(
                    bf::WIDGET_GADGET_DESTROY_NOTIFY,
                    &bf::WidgetGadgetDestroyNotify {
                        entity_id: req.entity_id,
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::USE_WIDGET_RETRACT_GADGET_RSP,
                &bf::UseWidgetRetractGadgetRsp {
                    entity_id: req.entity_id,
                    retcode: 0,
                },
            ));
            Some(out)
        }

        bf::WIDGET_DO_BAG_REQ => {
            let mut out = Vec::new();
            let mut material_id = 0u32;
            let mut retcode = 0i32;
            if let Ok(req) = bf::WidgetDoBagReq::decode(body) {
                material_id = req.material_id;
                if let Some(widget) =
                    cn::profile_resources::loaded().and_then(|res| res.widgets.get(&req.material_id).cloned())
                {
                    let loc = req
                        .location_info
                        .as_ref()
                        .or_else(|| req.widget_creator_info.as_ref().and_then(|c| c.location_info.as_ref()));
                    let pos = loc.and_then(|l| l.pos.as_ref());
                    let rot = loc.and_then(|l| l.rot.as_ref());
                    if widget.is_anchor_point {
                        place_anchor_point(
                            state,
                            ctx,
                            req.material_id,
                            widget.gadget_id,
                            widget.lasting_time,
                            pos,
                            rot,
                            &mut out,
                        );
                    } else if widget.fly_attach && (widget.ability_hash != 0 || widget.follow_gadget_id != 0) {
                        spawn_follow_widget(
                            state,
                            ctx,
                            req.material_id,
                            widget.follow_gadget_id,
                            widget.ability_hash,
                            &widget.ability_name,
                            &mut out,
                        );
                    } else if widget.gadget_id != 0 {
                        let _ = spawn_widget_gadget(
                            state,
                            ctx,
                            req.material_id,
                            widget.gadget_id,
                            widget.retract_and_create,
                            pos,
                            rot,
                            &mut out,
                        );
                    }
                }
            } else {
                retcode = -1;
            }
            out.push(OutboundPacket::encode(
                bf::WIDGET_DO_BAG_RSP,
                &bf::WidgetDoBagRsp { retcode, material_id },
            ));
            Some(out)
        }

        bf::CHANGE_WIDGET_BACKGROUND_ACTIVE_STATE_REQ => {
            let Ok(req) = bf::ChangeWidgetBackgroundActiveStateReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::CHANGE_WIDGET_BACKGROUND_ACTIVE_STATE_RSP,
                    &bf::ChangeWidgetBackgroundActiveStateRsp {
                        retcode: -1,
                        material_id: 0,
                    },
                )]);
            };
            if req.is_active {
                if state.background_active_widgets.len() < 64 {
                    state.background_active_widgets.insert(req.material_id);
                }
            } else {
                state.background_active_widgets.remove(&req.material_id);
            }
            Some(vec![
                OutboundPacket::encode(
                    bf::ALL_WIDGET_BACKGROUND_ACTIVE_STATE_NOTIFY,
                    &bf::AllWidgetBackgroundActiveStateNotify {
                        background_active_widget_list: state.background_active_widgets.iter().copied().collect(),
                    },
                ),
                OutboundPacket::encode(
                    bf::CHANGE_WIDGET_BACKGROUND_ACTIVE_STATE_RSP,
                    &bf::ChangeWidgetBackgroundActiveStateRsp {
                        retcode: 0,
                        material_id: req.material_id,
                    },
                ),
            ])
        }

        bf::SET_UP_LUNCH_BOX_WIDGET_REQ => {
            let Ok(req) = bf::SetUpLunchBoxWidgetReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_UP_LUNCH_BOX_WIDGET_RSP,
                    &bf::SetUpLunchBoxWidgetRsp {
                        retcode: -1,
                        lunch_box_data: None,
                    },
                )]);
            };
            if let Some(data) = req.lunch_box_data {
                state.lunch_box_slots = data.slot_material_map.into_iter().take(4).collect();
            }
            Some(vec![OutboundPacket::encode(
                bf::SET_UP_LUNCH_BOX_WIDGET_RSP,
                &bf::SetUpLunchBoxWidgetRsp {
                    retcode: 0,
                    lunch_box_data: Some(bf::LunchBoxData {
                        slot_material_map: state.lunch_box_slots.iter().map(|(&k, &v)| (k, v)).collect(),
                    }),
                },
            )])
        }

        bf::WIDGET_QUICK_HIT_TREE_REQ => {
            let req = bf::WidgetQuickHitTreeReq::decode(body).unwrap_or_default();
            let mut out = Vec::new();
            let mut wood_totals: BTreeMap<u32, u32> = BTreeMap::new();
            let resources = cn::profile_resources::loaded();
            let ext_gp = resources.as_ref().and_then(|r| r.extended_gameplay.as_ref());
            for info in &req.hit_tree_info_list {
                if let Some(&wood_id) = ext_gp.and_then(|eg| eg.tree_type_to_wood.get(&info.tree_type.to_string()))
                {
                    *wood_totals.entry(wood_id).or_insert(0) += 3;
                }
            }
            if !wood_totals.is_empty() {
                let mut store_items = Vec::new();
                let mut hints = Vec::new();
                for (wood_id, count) in wood_totals {
                    if let Some((store_item, hint)) = grant_wood(state, ctx.uid, ctx.inventory, wood_id, count) {
                        hints.push(hint);
                        store_items.push(store_item);
                    }
                }
                out.extend(wood_drop_packets(
                    store_items,
                    hints,
                    ctx.player_position
                        .is_valid_position()
                        .then(|| ctx.player_position.clone()),
                    ext_gp.and_then(|resources| resources.tree_drop_reason),
                ));
            }
            out.push(OutboundPacket::encode(
                bf::WIDGET_QUICK_HIT_TREE_RSP,
                &bf::WidgetQuickHitTreeRsp { retcode: 0 },
            ));
            Some(out)
        }

        bf::WIDGET_CAPTURE_ANIMAL_REQ => {
            let Ok(req) = bf::WidgetCaptureAnimalReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::WIDGET_CAPTURE_ANIMAL_RSP,
                    &bf::WidgetCaptureAnimalRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            Some(vec![OutboundPacket::encode(
                bf::WIDGET_CAPTURE_ANIMAL_RSP,
                &bf::WidgetCaptureAnimalRsp {
                    retcode: 0,
                    entity_id: req.entity_id,
                    material_id: req.material_id,
                    pos: req.pos,
                },
            )])
        }

        bf::GET_FRIEND_SHOW_NAME_CARD_INFO_REQ => {
            let req = bf::GetFriendShowNameCardInfoReq::decode(body).unwrap_or_default();
            let uid = if req.uid == 0 { ctx.uid } else { req.uid };
            let cards = if uid == cn::chat::bot_uid() {
                vec![runtime_rules().name_card]
            } else {
                state.show_name_card_ids.clone()
            };
            Some(vec![OutboundPacket::encode(
                bf::GET_FRIEND_SHOW_NAME_CARD_INFO_RSP,
                &bf::GetFriendShowNameCardInfoRsp {
                    uid,
                    show_name_card_id_list: cards,
                    retcode: 0,
                },
            )])
        }

        bf::GET_BEYOND_PLAYER_SOCIAL_INFO_REQ => {
            let req = bf::GetBeyondPlayerSocialInfoReq::decode(body).unwrap_or_default();
            let mut list = Vec::new();
            let mut invalid = Vec::new();
            for uid in req.player_uid_list {
                if uid == ctx.uid || uid == 0 {
                    list.push(bf::BeyondPlayerSocialInfo {
                        uid: ctx.uid,
                        beyond_player_level: 60,
                        nickname: state.nickname.clone(),
                        signature: state.signature.clone(),
                        total_achievement_value: 1200,
                        is_enabled_beyond: false,
                        name_card_id: ctx.name_card_id,
                        is_active_beyond: false,
                        profile_picture: Some(bf::ProfilePicture {
                            avatar_id: ctx.avatar_id,
                            costume_id: 0,
                            profile_picture_id: ctx.profile_picture_id,
                            profile_frame_id: ctx.profile_frame_id,
                        }),
                        is_open_beyond: false,
                        is_enabled: false,
                    });
                } else if uid == cn::chat::bot_uid() {
                    list.push(bf::BeyondPlayerSocialInfo {
                        uid: cn::chat::bot_uid(),
                        beyond_player_level: 60,
                        nickname: astralia_core::domain::CHAT_BOT_NAME.to_string(),
                        signature: astralia_core::domain::CHAT_BOT_SIGNATURE.to_string(),
                        total_achievement_value: 1200,
                        is_enabled_beyond: false,
                        name_card_id: runtime_rules().name_card,
                        is_active_beyond: false,
                        profile_picture: Some(bf::ProfilePicture {
                            avatar_id: runtime_rules().traveler_girl,
                            costume_id: 0,
                            profile_picture_id: 2,
                            profile_frame_id: runtime_rules().frame,
                        }),
                        is_open_beyond: false,
                        is_enabled: false,
                    });
                } else {
                    invalid.push(uid);
                }
            }
            Some(vec![OutboundPacket::encode(
                bf::GET_BEYOND_PLAYER_SOCIAL_INFO_RSP,
                &bf::GetBeyondPlayerSocialInfoRsp {
                    retcode: 0,
                    beyond_player_social_info_list: list,
                    invalid_player_uid_list: invalid,
                    param: req.param,
                },
            )])
        }

        bf::CHANGE_GAME_TIME_REQ => {
            let Ok(req) = bf::ChangeGameTimeReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::CHANGE_GAME_TIME_RSP,
                    &bf::ChangeGameTimeRsp {
                        extra_days: 0,
                        cur_game_time: state.current_game_time(),
                        retcode: -1,
                    },
                )]);
            };
            state.set_game_time(req.game_time % 1440);
            Some(vec![OutboundPacket::encode(
                bf::CHANGE_GAME_TIME_RSP,
                &bf::ChangeGameTimeRsp {
                    extra_days: req.extra_days,
                    cur_game_time: state.game_time,
                    retcode: 0,
                },
            )])
        }

        bf::ADJUST_WORLD_LEVEL_REQ => {
            let request = bf::AdjustWorldLevelReq::decode(body).ok().filter(|req| {
                (1..=astralia_protocol::values::SANDBOX_WORLD_LEVEL).contains(&req.expect_world_level)
            });
            let Some((req, keys)) = request.zip(world_level_properties()) else {
                return Some(vec![OutboundPacket::encode(
                    bf::ADJUST_WORLD_LEVEL_RSP,
                    &bf::AdjustWorldLevelRsp {
                        after_world_level: state.world_level,
                        retcode: -1,
                        cd_over_time: 0,
                    },
                )]);
            };
            let prev_wl = state.world_level;
            let next_wl = req.expect_world_level;
            state.world_level = next_wl;
            let properties = cn::world_level_property_updates(keys, next_wl);
            Some(vec![
                OutboundPacket::encode(
                    bf::ADJUST_WORLD_LEVEL_RSP,
                    &bf::AdjustWorldLevelRsp {
                        after_world_level: next_wl,
                        retcode: 0,
                        cd_over_time: 0,
                    },
                ),
                OutboundPacket::encode(bf::PLAYER_PROP_NOTIFY, &bf::PlayerPropNotify { prop_map: properties }),
                OutboundPacket::encode(
                    bf::PLAYER_PROP_CHANGE_REASON_NOTIFY,
                    &bf::PlayerPropChangeReasonNotify {
                        old_value: prev_wl as f32,
                        cur_value: next_wl as f32,
                        reason: keys.manual_change,
                        prop_type: keys.current,
                    },
                ),
                OutboundPacket::encode(cn::scene_context::WORLD_DATA, &cn::scene_context::world_data(next_wl)),
            ])
        }

        bf::SCENE_WEATHER_FORCAST_REQ => {
            let area = bf::SceneWeatherForcastReq::decode(body)
                .ok()
                .map(|req| req.weather_area_id);
            let forecast = area
                .and_then(|area| {
                    state
                        .weather
                        .forecast(ctx.scene_id, area, ctx.now_ms, std::time::Instant::now())
                })
                .unwrap_or_else(|| bf::SceneWeatherForcastRsp {
                    retcode: -1,
                    ..Default::default()
                });
            Some(vec![OutboundPacket::encode(bf::SCENE_WEATHER_FORCAST_RSP, &forecast)])
        }

        bf::PLAYER_SET_PAUSE_REQ => {
            let Ok(req) = bf::PlayerSetPauseReq::decode(body) else {
                return Some(Vec::new());
            };
            Some(vec![OutboundPacket::encode(
                cn::scene_context::SCENE_TIME,
                &state.scene_pause(ctx.scene_id, req.is_paused, std::time::Instant::now()),
            )])
        }

        bf::GET_INVESTIGATION_MONSTER_REQ => {
            let req = bf::GetInvestigationMonsterReq::decode(body).unwrap_or_default();
            let filter_cities: BTreeSet<u32> = req.city_id_list.iter().copied().collect();
            let profile = cn::profile_resources::loaded();
            let monster_list: Vec<bf::InvestigationMonster> = profile
                .as_ref()
                .and_then(|res| res.investigations.as_ref())
                .into_iter()
                .flat_map(|inv| inv.monsters.iter())
                .filter(|m| filter_cities.is_empty() || filter_cities.contains(&m.city_id))
                .map(|m| bf::InvestigationMonster {
                    id: m.id,
                    lock_state: 0,
                    city_id: m.city_id,
                    investigation_monster_detail_list: handbook_target(m, ctx)
                        .into_iter()
                        .map(|location| {
                            let [x, y, z] = location.position;
                            bf::InvestigationMonsterDetail {
                                pos: Some(bf::Vector { x, y, z }),
                                level: location.level.max(1),
                                is_alive: true,
                                monster_config: Some(bf::InvestigationMonsterConfig {
                                    scene_id: location.scene_id,
                                    monster_id: location.monster_id,
                                    group_id: location.group_id,
                                }),
                                resin: m.resin,
                                ..Default::default()
                            }
                        })
                        .collect(),
                })
                .collect();
            Some(vec![OutboundPacket::encode(
                bf::GET_INVESTIGATION_MONSTER_RSP,
                &bf::GetInvestigationMonsterRsp {
                    retcode: 0,
                    is_for_mark: req.is_for_mark,
                    monster_list,
                },
            )])
        }

        bf::SET_PLAYER_PROP_REQ => {
            let _ = bf::SetPlayerPropReq::decode(body);
            Some(Vec::new())
        }

        bf::PLAYER_COOK_ARGS_REQ => {
            let _ = bf::PlayerCookArgsReq::decode(body);
            Some(vec![OutboundPacket::encode(
                bf::PLAYER_COOK_ARGS_RSP,
                &bf::PlayerCookArgsRsp {
                    qte_range_ratio: 1.0,
                    retcode: 0,
                },
            )])
        }

        bf::PLAYER_COOK_REQ => {
            let request = bf::PlayerCookReq::decode(body);
            let result = request
                .as_ref()
                .map_err(|_| -1)
                .and_then(|req| cook(state, ctx, req.clone(), &mut rand::rng()));
            Some(result.unwrap_or_else(|retcode| {
                vec![OutboundPacket::encode(
                    bf::PLAYER_COOK_RSP,
                    &bf::PlayerCookRsp {
                        retcode,
                        ..Default::default()
                    },
                )]
            }))
        }

        bf::FORGE_START_REQ => {
            let Ok(req) = bf::ForgeStartReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::FORGE_START_RSP,
                    &bf::ForgeStartRsp { retcode: -1 },
                )]);
            };
            let now_s = (ctx.now_ms / 1000) as u32;
            advance_forge_queues(state, now_s);
            let resources = cn::profile_resources::loaded();
            let recipe = resources.as_ref().and_then(|res| res.forge_entries.get(&req.forge_id));
            if state.forge_queues.len() >= 4
                || req.forge_count == 0
                || req.forge_count > 999
                || (resources.as_ref().is_some_and(|res| !res.forge_entries.is_empty()) && recipe.is_none())
                || resources
                    .as_ref()
                    .and_then(|res| res.recipes.as_ref())
                    .is_some_and(|recipes| !forge_unlocked(state, recipes, req.forge_id))
            {
                return Some(vec![OutboundPacket::encode(
                    bf::FORGE_START_RSP,
                    &bf::ForgeStartRsp { retcode: 1 },
                )]);
            }
            let queue_id = state.next_forge_queue_id.max(1);
            state.next_forge_queue_id = queue_id.wrapping_add(1).max(1);
            let queue_data = bf::ForgeQueueData {
                finish_count: req.forge_count,
                forge_id: req.forge_id,
                avatar_id: req.avatar_id,
                next_finish_timestamp: 0,
                total_finish_timestamp: 0,
                queue_id,
                unfinish_count: 0,
            };
            state.forge_queues.insert(queue_id, queue_data.clone());
            let mut queue_map = std::collections::HashMap::new();
            queue_map.insert(queue_id, queue_data);
            Some(vec![
                OutboundPacket::encode(
                    bf::FORGE_QUEUE_DATA_NOTIFY,
                    &bf::ForgeQueueDataNotify {
                        removed_forge_queue_list: Vec::new(),
                        forge_queue_map: queue_map,
                    },
                ),
                OutboundPacket::encode(bf::FORGE_START_RSP, &bf::ForgeStartRsp { retcode: 0 }),
            ])
        }

        bf::FORGE_QUEUE_MANIPULATE_REQ => {
            let Ok(req) = bf::ForgeQueueManipulateReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::FORGE_QUEUE_MANIPULATE_RSP,
                    &bf::ForgeQueueManipulateRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let now_s = (ctx.now_ms / 1000) as u32;
            advance_forge_queues(state, now_s);
            const RECEIVE_OUTPUT: i32 = 0;
            const STOP_FORGE: i32 = 1;
            let failure = || {
                OutboundPacket::encode(
                    bf::FORGE_QUEUE_MANIPULATE_RSP,
                    &bf::ForgeQueueManipulateRsp {
                        retcode: -1,
                        manipulate_type: req.manipulate_type,
                        ..Default::default()
                    },
                )
            };
            let Some(queue) = state.forge_queues.get(&req.forge_queue_id) else {
                return Some(vec![failure()]);
            };
            let mut out = Vec::new();
            let mut output_items = Vec::new();
            let mut update = bf::ForgeQueueDataNotify::default();
            match req.manipulate_type {
                RECEIVE_OUTPUT if queue.finish_count > 0 => {
                    let Some(entry) = cn::profile_resources::loaded()
                        .and_then(|res| res.forge_entries.get(&queue.forge_id).cloned())
                        .filter(|entry| entry.result_id != 0)
                    else {
                        return Some(vec![failure()]);
                    };
                    let count = entry.result_count.max(1).saturating_mul(queue.finish_count);
                    let item = grant_material_item(state, ctx, entry.result_id, count);
                    output_items.push(bf::ItemHint {
                        item_id: item.item_id,
                        count,
                        is_new: false,
                        guid: item.guid,
                    });
                    out.push(OutboundPacket::encode(
                        cn::STORE_CHANGE_NOTIFY,
                        &cn::StoreChange {
                            store: 1,
                            items: vec![item],
                        },
                    ));
                    let queue = state.forge_queues.get_mut(&req.forge_queue_id).unwrap();
                    queue.finish_count = 0;
                    if queue.unfinish_count > 0 {
                        update.forge_queue_map.insert(req.forge_queue_id, queue.clone());
                    } else {
                        update.removed_forge_queue_list.push(req.forge_queue_id);
                    }
                }
                STOP_FORGE => update.removed_forge_queue_list.push(req.forge_queue_id),
                _ => return Some(vec![failure()]),
            }
            if !update.removed_forge_queue_list.is_empty() {
                state.forge_queues.remove(&req.forge_queue_id);
            }
            out.push(OutboundPacket::encode(bf::FORGE_QUEUE_DATA_NOTIFY, &update));
            out.push(OutboundPacket::encode(
                bf::FORGE_QUEUE_MANIPULATE_RSP,
                &bf::ForgeQueueManipulateRsp {
                    retcode: 0,
                    item_param_list: Vec::new(),
                    manipulate_type: req.manipulate_type,
                    take_item_param_list: output_items,
                    forge_data_list: Vec::new(),
                },
            ));
            Some(out)
        }

        bf::PLAYER_COMPOUND_MATERIAL_REQ => {
            let Ok(req) = bf::PlayerCompoundMaterialReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::PLAYER_COMPOUND_MATERIAL_RSP,
                    &bf::PlayerCompoundMaterialRsp {
                        compound_que_data: None,
                        retcode: -1,
                    },
                )]);
            };
            if state.compound_queues.len() >= 4 {
                return Some(vec![OutboundPacket::encode(
                    bf::PLAYER_COMPOUND_MATERIAL_RSP,
                    &bf::PlayerCompoundMaterialRsp {
                        compound_que_data: None,
                        retcode: 1,
                    },
                )]);
            }
            let count = req.count.clamp(1, 99);
            let entry = bf::CompoundQueueData {
                compound_entry_id: 0,
                compound_id: req.compound_id,
                compound_group_id: count,
                compound_config_id: 0,
            };
            state.compound_queues.push(entry.clone());
            let unlock_compound_list = cn::profile_resources::loaded()
                .map(|r| r.compound_ids.clone())
                .unwrap_or_default();
            Some(vec![
                OutboundPacket::encode(
                    bf::COMPOUND_DATA_NOTIFY,
                    &bf::CompoundDataNotify {
                        unlock_compound_list,
                        compound_que_data_list: state.compound_queues.clone(),
                    },
                ),
                OutboundPacket::encode(
                    bf::PLAYER_COMPOUND_MATERIAL_RSP,
                    &bf::PlayerCompoundMaterialRsp {
                        compound_que_data: Some(entry),
                        retcode: 0,
                    },
                ),
            ])
        }

        bf::TAKE_COMPOUND_OUTPUT_REQ => {
            let Ok(req) = bf::TakeCompoundOutputReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::TAKE_COMPOUND_OUTPUT_RSP,
                    &bf::TakeCompoundOutputRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            if req.is_claim_all {
                state.compound_queues.clear();
            } else {
                state.compound_queues.retain(|q| q.compound_id != req.compound_id);
            }
            let unlock_compound_list = cn::profile_resources::loaded()
                .map(|r| r.compound_ids.clone())
                .unwrap_or_default();
            Some(vec![
                OutboundPacket::encode(
                    bf::COMPOUND_DATA_NOTIFY,
                    &bf::CompoundDataNotify {
                        unlock_compound_list,
                        compound_que_data_list: state.compound_queues.clone(),
                    },
                ),
                OutboundPacket::encode(
                    bf::TAKE_COMPOUND_OUTPUT_RSP,
                    &bf::TakeCompoundOutputRsp {
                        retcode: 0,
                        take_delta_list: Vec::new(),
                        item_list: Vec::new(),
                    },
                ),
            ])
        }

        bf::SYNTHESIS_CITY_REQ => {
            let mut out = Vec::new();
            if let Some(res) = cn::profile_resources::loaded() {
                if !res.compound_ids.is_empty() || !state.compound_queues.is_empty() {
                    out.push(OutboundPacket::encode(
                        bf::COMPOUND_DATA_NOTIFY,
                        &bf::CompoundDataNotify {
                            unlock_compound_list: res.compound_ids.clone(),
                            compound_que_data_list: state.compound_queues.clone(),
                        },
                    ));
                }
            }
            Some(out)
        }

        bf::AVATAR_UPGRADE_REQ => {
            let Ok(req) = bf::AvatarUpgradeReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::AVATAR_UPGRADE_RSP,
                    &bf::AvatarUpgradeRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let prop_level = astralia_protocol::values::PROP_AVATAR_LEVEL;
            let avatar_id = state
                .avatars
                .values()
                .find(|a| a.guid == req.avatar_guid)
                .map(|a| a.avatar_id);
            let old_level = avatar_id
                .and_then(|id| state.avatar_levels.get(&id).copied())
                .or_else(|| {
                    state
                        .avatars
                        .values()
                        .find(|a| a.guid == req.avatar_guid)
                        .and_then(|a| a.properties.get(&prop_level))
                        .map(|p| p.integer as u32)
                })
                .unwrap_or(90);
            let max_level = avatar_id
                .and_then(|id| state.avatar_extra_levels.get(&id).copied())
                .filter(|&lv| lv > 90)
                .unwrap_or(90);
            let add_levels: u32 = req.item_param_list.iter().map(|i| i.count).sum::<u32>().clamp(1, 90);
            let cur_level = old_level.saturating_add(add_levels).min(max_level);
            if let Some(id) = avatar_id {
                state.avatar_levels.insert(id, cur_level);
                if let Some(av) = state.avatars.get_mut(&id) {
                    av.properties.insert(
                        prop_level,
                        cn::PlayerProperty {
                            kind: prop_level,
                            integer: i64::from(cur_level),
                            value: i64::from(cur_level),
                        },
                    );
                }
            }
            let mut prop_map = HashMap::new();
            prop_map.insert(prop_level, i64::from(cur_level));
            Some(vec![
                OutboundPacket::encode(
                    bf::AVATAR_PROP_NOTIFY,
                    &bf::AvatarPropNotify {
                        avatar_guid: req.avatar_guid,
                        prop_map,
                    },
                ),
                OutboundPacket::encode(
                    bf::AVATAR_UPGRADE_RSP,
                    &bf::AvatarUpgradeRsp {
                        retcode: 0,
                        cur_level,
                        avatar_guid: req.avatar_guid,
                        old_level,
                    },
                ),
            ])
        }

        bf::AVATAR_PROMOTE_REQ => {
            let Ok(req) = bf::AvatarPromoteReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::AVATAR_PROMOTE_RSP,
                    &bf::AvatarPromoteRsp { retcode: -1, guid: 0 },
                )]);
            };
            let prop_break = astralia_protocol::values::PROP_AVATAR_PROMOTE;
            let avatar_id = state.avatars.values().find(|a| a.guid == req.guid).map(|a| a.avatar_id);
            let next_promote = avatar_id
                .and_then(|id| state.avatar_promote_levels.get(&id).copied())
                .map_or(6, |lv| lv.saturating_add(1).min(6));
            if let Some(id) = avatar_id {
                state.avatar_promote_levels.insert(id, next_promote);
                if let Some(av) = state.avatars.get_mut(&id) {
                    av.properties.insert(
                        prop_break,
                        cn::PlayerProperty {
                            kind: prop_break,
                            integer: i64::from(next_promote),
                            value: i64::from(next_promote),
                        },
                    );
                }
            }
            let mut prop_map = HashMap::new();
            prop_map.insert(prop_break, i64::from(next_promote));
            Some(vec![
                OutboundPacket::encode(
                    bf::AVATAR_PROP_NOTIFY,
                    &bf::AvatarPropNotify {
                        avatar_guid: req.guid,
                        prop_map,
                    },
                ),
                OutboundPacket::encode(
                    bf::AVATAR_PROMOTE_RSP,
                    &bf::AvatarPromoteRsp {
                        retcode: 0,
                        guid: req.guid,
                    },
                ),
            ])
        }

        bf::AVATAR_PROMOTE_GET_REWARD_REQ => {
            let Ok(req) = bf::AvatarPromoteGetRewardReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::AVATAR_PROMOTE_GET_REWARD_RSP,
                    &bf::AvatarPromoteGetRewardRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            if state.claimed_promote_rewards.len() < 1024 {
                state
                    .claimed_promote_rewards
                    .insert((req.avatar_guid, req.promote_level));
            }
            Some(vec![OutboundPacket::encode(
                bf::AVATAR_PROMOTE_GET_REWARD_RSP,
                &bf::AvatarPromoteGetRewardRsp {
                    retcode: 0,
                    reward_id: 0,
                    promote_level: req.promote_level,
                    avatar_guid: req.avatar_guid,
                },
            )])
        }

        bf::WEAPON_UPGRADE_REQ => {
            let Ok(req) = bf::WeaponUpgradeReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::WEAPON_UPGRADE_RSP,
                    &bf::WeaponUpgradeRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let level = ctx
                .inventory
                .get(&req.target_weapon_guid)
                .and_then(|item| item.equipment.as_ref())
                .and_then(|eq| eq.weapon.as_ref())
                .map_or(90, |w| w.level);
            Some(vec![OutboundPacket::encode(
                bf::WEAPON_UPGRADE_RSP,
                &bf::WeaponUpgradeRsp {
                    old_level: level,
                    retcode: 0,
                    target_weapon_guid: req.target_weapon_guid,
                    cur_level: level,
                    item_param_list: Vec::new(),
                },
            )])
        }

        bf::WEAPON_PROMOTE_REQ => {
            let Ok(req) = bf::WeaponPromoteReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::WEAPON_PROMOTE_RSP,
                    &bf::WeaponPromoteRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let promote = ctx
                .inventory
                .get(&req.target_weapon_guid)
                .and_then(|item| item.equipment.as_ref())
                .and_then(|eq| eq.weapon.as_ref())
                .map_or(6, |w| w.promote);
            Some(vec![OutboundPacket::encode(
                bf::WEAPON_PROMOTE_RSP,
                &bf::WeaponPromoteRsp {
                    promote_id: promote,
                    weapon_id: promote,
                    target_weapon_guid: req.target_weapon_guid,
                    retcode: 0,
                },
            )])
        }

        bf::WEAPON_AWAKEN_REQ => {
            let Ok(req) = bf::WeaponAwakenReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::WEAPON_AWAKEN_RSP,
                    &bf::WeaponAwakenRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            Some(vec![OutboundPacket::encode(
                bf::WEAPON_AWAKEN_RSP,
                &bf::WeaponAwakenRsp {
                    avatar_guid: 0,
                    target_weapon_awaken_level: 4,
                    weapon_awaken_value_map: std::collections::HashMap::new(),
                    retcode: 0,
                    weapon_map: std::collections::HashMap::new(),
                    target_weapon_guid: req.target_weapon_guid,
                },
            )])
        }

        bf::RELIQUARY_UPGRADE_REQ => {
            let Ok(req) = bf::ReliquaryUpgradeReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::RELIQUARY_UPGRADE_RSP,
                    &bf::ReliquaryUpgradeRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let level = ctx
                .inventory
                .get(&req.target_reliquary_guid)
                .and_then(|item| item.equipment.as_ref())
                .and_then(|eq| eq.reliquary.as_ref())
                .map_or(21, |r| r.level);
            Some(vec![OutboundPacket::encode(
                bf::RELIQUARY_UPGRADE_RSP,
                &bf::ReliquaryUpgradeRsp {
                    retcode: 0,
                    reliquary_id_list: Vec::new(),
                    cur_level: level,
                    target_reliquary_guid: req.target_reliquary_guid,
                    power_up_rate: 1,
                    reliquary_config_id_list: Vec::new(),
                    old_level: level,
                },
            )])
        }

        bf::EVT_AVATAR_LOCK_CHAIR_REQ => {
            let req = bf::EvtAvatarLockChairReq::decode(body).unwrap_or_default();
            state.seated_chair = Some((ctx.active_avatar_entity, req.chair_id));
            Some(vec![OutboundPacket::encode(
                bf::EVT_AVATAR_LOCK_CHAIR_RSP,
                &bf::EvtAvatarLockChairRsp {
                    direction: req.direction,
                    retcode: 0,
                    chair_id: req.chair_id,
                    position: req.position,
                    entity_id: ctx.active_avatar_entity,
                },
            )])
        }

        bf::EVT_AVATAR_SIT_DOWN_NOTIFY => {
            let Ok(req) = bf::EvtAvatarSitDownNotify::decode(body) else {
                return Some(Vec::new());
            };
            state.seated_chair = Some((req.entity_id, req.chair_id));
            Some(vec![OutboundPacket::encode(bf::EVT_AVATAR_SIT_DOWN_NOTIFY, &req)])
        }

        bf::EVT_AVATAR_STAND_UP_NOTIFY => {
            let Ok(req) = bf::EvtAvatarStandUpNotify::decode(body) else {
                return Some(Vec::new());
            };
            state.seated_chair = None;
            Some(vec![OutboundPacket::encode(bf::EVT_AVATAR_STAND_UP_NOTIFY, &req)])
        }

        bf::ANCHOR_POINT_OP_REQ => {
            let Ok(req) = bf::AnchorPointOpReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::ANCHOR_POINT_OP_RSP,
                    &bf::AnchorPointOpRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let mut out = Vec::new();
            let mut retcode = 0;
            match req.anchor_point_op_type {
                1 => {
                    if let Some(ap) = state.anchor_points.get(&req.anchor_point_id)
                        && let Some(pos) = ap.pos.as_ref()
                    {
                        state.pending_teleport = Some((ap.scene_id, pos.x, pos.y, pos.z));
                    } else {
                        retcode = 1;
                    }
                }
                2 => {
                    if state.anchor_points.remove(&req.anchor_point_id).is_some() {
                        if let Some(eid) = state.anchor_point_entities.remove(&req.anchor_point_id) {
                            state.placed_widget_gadgets.remove(&eid);
                            out.push(OutboundPacket::encode(
                                cn::ENTITY_DISAPPEAR_NOTIFY,
                                &cn::EntityDisappear {
                                    vision: 2,
                                    param: 0,
                                    entities: vec![eid],
                                },
                            ));
                            out.push(OutboundPacket::encode(
                                bf::WIDGET_GADGET_DESTROY_NOTIFY,
                                &bf::WidgetGadgetDestroyNotify { entity_id: eid },
                            ));
                        }
                        out.push(OutboundPacket::encode(
                            bf::ANCHOR_POINT_DATA_NOTIFY,
                            &bf::AnchorPointDataNotify {
                                anchor_point_list: state.anchor_points.values().cloned().collect(),
                            },
                        ));
                    } else {
                        retcode = 1;
                    }
                }
                _ => retcode = 1,
            }
            out.push(OutboundPacket::encode(
                bf::ANCHOR_POINT_OP_RSP,
                &bf::AnchorPointOpRsp {
                    retcode,
                    anchor_point_op_type: req.anchor_point_op_type,
                    anchor_point_id: req.anchor_point_id,
                },
            ));
            Some(out)
        }

        bf::GADGET_INTERACT_REQ => {
            let Ok(req) = bf::GadgetInteractReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::GADGET_INTERACT_RSP,
                    &bf::GadgetInteractRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let resources = cn::profile_resources::loaded();
            let (interact_type, matched_offering, is_synthesis) = resources
                .as_ref()
                .and_then(|res| {
                    res.scene_gadgets.as_ref().map(|sg| {
                        let active_ui = sg
                            .gadgets
                            .iter()
                            .find(|gadget| {
                                req.gadget_entity_id != 0
                                    && gadget.scene_id == ctx.scene_id
                                    && (req.gadget_id == 0 || req.gadget_id == gadget.gadget_id)
                                    && state.spawned_scene_gadgets.get(&(gadget.scene_id, gadget.point_id))
                                        == Some(&req.gadget_entity_id)
                            })
                            .map(|gadget| gadget.kind.as_str());
                        let is_synthesis = (sg.synthesis_gadget_id != 0
                            && req.gadget_id == sg.synthesis_gadget_id)
                            || active_ui == Some("synthesis");
                        let is_ui = is_synthesis
                            || active_ui == Some("tps_challenge")
                            || (sg.cook_gadget_id != 0 && req.gadget_id == sg.cook_gadget_id)
                            || (sg.forge_gadget_id != 0 && req.gadget_id == sg.forge_gadget_id);
                        if is_ui {
                            (15, 0, is_synthesis)
                        } else if sg
                            .gadgets
                            .iter()
                            .any(|g| g.gadget_id == req.gadget_id && g.kind == "statue")
                        {
                            (4, 0, false)
                        } else if let Some(offering) =
                            offering_interaction(state, ctx.scene_id, &req, sg, &res.offering_group_suites)
                        {
                            (15, offering, false)
                        } else {
                            (1, 0, false)
                        }
                    })
                })
                .unwrap_or((1, 0, false));
            let mut out = Vec::new();
            if is_synthesis
                && let Some(res) = resources.as_ref()
                && (!res.compound_ids.is_empty() || !state.compound_queues.is_empty())
            {
                out.push(OutboundPacket::encode(
                    bf::COMPOUND_DATA_NOTIFY,
                    &bf::CompoundDataNotify {
                        unlock_compound_list: res.compound_ids.clone(),
                        compound_que_data_list: state.compound_queues.clone(),
                    },
                ));
            }
            if matched_offering > 0 {
                let max_level = cn::profile_resources::loaded()
                    .and_then(|res| res.offerings.get(&matched_offering).copied())
                    .unwrap_or(50);
                let level = state
                    .offerings_level
                    .get(&matched_offering)
                    .copied()
                    .unwrap_or(max_level)
                    .max(max_level);
                let data = bf::PlayerOfferingData {
                    is_first_interact: false,
                    is_new_max_level: false,
                    taken_level_reward_list: (1..=level).collect(),
                    level,
                    offering_id: matched_offering,
                };
                out.push(OutboundPacket::encode(
                    bf::PLAYER_OFFERING_DATA_NOTIFY,
                    &bf::PlayerOfferingDataNotify {
                        offering_data_list: vec![data.clone()],
                    },
                ));
                out.push(OutboundPacket::encode(
                    bf::PLAYER_OFFERING_RSP,
                    &bf::PlayerOfferingRsp {
                        item_list: Vec::new(),
                        retcode: 0,
                        offering_data: Some(data),
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::GADGET_INTERACT_RSP,
                &bf::GadgetInteractRsp {
                    gadget_id: req.gadget_id,
                    retcode: 0,
                    interact_type,
                    op_type: req.op_type,
                    gadget_entity_id: req.gadget_entity_id,
                    gadget_config_id: req.gadget_config_id,
                },
            ));
            Some(out)
        }

        ef::HIT_TREE_NOTIFY => {
            let Ok(req) = ef::HitTreeNotify::decode(body) else {
                return Some(Vec::new());
            };
            let resources = cn::profile_resources::loaded();
            let Some(gameplay) = resources.as_ref().and_then(|r| r.extended_gameplay.as_ref()) else {
                return Some(Vec::new());
            };
            let Some(&wood_id) = gameplay.tree_type_to_wood.get(&req.tree_type.to_string()) else {
                return Some(Vec::new());
            };
            let Some(&delay_ms) = gameplay
                .wood_attract_delay_ms
                .get(&wood_id)
                .filter(|&&delay| (1..=60_000).contains(&delay))
            else {
                return Some(Vec::new());
            };
            let Some(&gadget) = gameplay.wood_drop_gadgets.get(&wood_id).filter(|&&id| id != 0) else {
                return Some(Vec::new());
            };
            let Some(position) = req
                .drop_pos
                .as_ref()
                .filter(|pos| pos.is_valid_position())
                .or_else(|| req.tree_pos.as_ref().filter(|pos| pos.is_valid_position()))
                .cloned()
            else {
                return Some(Vec::new());
            };
            if state.pending_tree_pickups.len() >= 64 {
                return Some(Vec::new());
            }
            let entity = state.next_local_gadget_entity();
            let attract_at = ctx.now_ms.saturating_add(delay_ms);
            state.pending_tree_pickups.push(PendingTreePickup {
                item: wood_id,
                entity,
                gadget,
                scene: ctx.scene_id,
                attract_at,
                ready_ms: attract_at.saturating_add(5_000),
                position: position.clone(),
                reason: gameplay.tree_drop_reason,
            });
            let (cmd_id, body) =
                cn::world::scene_gadget_appear_body(cn::world::attract_item(entity, wood_id, gadget, position));
            Some(vec![OutboundPacket { cmd_id, body }])
        }

        ef::PERSONAL_LINE_ALL_DATA_REQ => {
            let res = cn::profile_resources::loaded();
            let rsp = if let Some(ext) = res.as_deref().and_then(|r| r.extended_gameplay.as_ref()) {
                build_personal_line_all_data(ext)
            } else {
                ef::PersonalLineAllDataRsp {
                    personal_entry_id_list: state.unlocked_personal_lines.iter().copied().collect(),
                    ..Default::default()
                }
            };
            Some(vec![OutboundPacket::encode(ef::PERSONAL_LINE_ALL_DATA_RSP, &rsp)])
        }

        ef::ICE_CREATURE_SET_TYPE_GADGET_REQ => {
            let req = ef::IceCreatureSetTypeGadgetReq::decode(body).unwrap_or_default();
            let resources = cn::profile_resources::loaded();
            let content = resources.as_ref().and_then(|res| res.snezhnaya_content.as_ref());
            let mut retcode = ef::RET_ICE_CREATURE_GADGET_NOT_UNLOCKED;
            let mut out = Vec::new();
            if let Some(snez) = content
                && matches!(req.auto_replace, 0..=2)
                && snez.ice_type(req.gadget_id).is_some_and(|entry| entry.id == req.r#type)
            {
                let auto_replace = if req.auto_replace == 0 { 1 } else { req.auto_replace };
                state
                    .ice_creature_type_gadgets
                    .insert(req.r#type, (req.gadget_id, auto_replace));
                out.push(OutboundPacket::encode(
                    ef::ICE_CREATURE_ALL_INFO_UPDATE_NOTIFY,
                    &build_ice_creature_all_info(state, snez, false),
                ));
                retcode = 0;
            }
            out.push(OutboundPacket::encode(
                ef::ICE_CREATURE_UPDATE_RSP,
                &ef::IceCreatureUpdateRsp { retcode },
            ));
            Some(out)
        }

        bf::AVATAR_CHANGE_WEAPON_SKIN_REQ => {
            let Ok(req) = bf::AvatarChangeWeaponSkinReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::AVATAR_CHANGE_WEAPON_SKIN_RSP,
                    &bf::AvatarChangeWeaponSkinRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            let guids: Vec<u64> = req.avatar_guid_list.into_iter().take(256).collect();
            for &guid in &guids {
                if req.weapon_skin_id == 0 {
                    state.avatar_weapon_skins.remove(&guid);
                } else {
                    state.avatar_weapon_skins.insert(guid, req.weapon_skin_id);
                }
            }
            let notify = build_weapon_skin_notify(state, ctx.now_ms);
            Some(vec![
                OutboundPacket::encode(bf::AVATAR_WEAPON_SKIN_DATA_NOTIFY, &notify),
                OutboundPacket::encode(
                    bf::AVATAR_CHANGE_WEAPON_SKIN_RSP,
                    &bf::AvatarChangeWeaponSkinRsp {
                        retcode: 0,
                        weapon_skin_id: req.weapon_skin_id,
                        fail_avatar_guid_list: Vec::new(),
                        avatar_guid_list: guids,
                    },
                ),
            ])
        }

        bf::AVATAR_CHANGE_TRACE_EFFECT_REQ => {
            let Ok(req) = bf::AvatarChangeTraceEffectReq::decode(body) else {
                return Some(vec![OutboundPacket::encode(
                    bf::AVATAR_CHANGE_TRACE_EFFECT_RSP,
                    &bf::AvatarChangeTraceEffectRsp {
                        retcode: -1,
                        ..Default::default()
                    },
                )]);
            };
            if req.trace_effect_id == 0 {
                state.avatar_trace_effects.remove(&req.avatar_guid);
            } else {
                state.avatar_trace_effects.insert(req.avatar_guid, req.trace_effect_id);
            }
            Some(vec![OutboundPacket::encode(
                bf::AVATAR_CHANGE_TRACE_EFFECT_RSP,
                &bf::AvatarChangeTraceEffectRsp {
                    avatar_guid: req.avatar_guid,
                    trace_effect_id: req.trace_effect_id,
                    retcode: 0,
                },
            )])
        }

        bf::ADVENTURE_HANDBOOK_MARK_REQ => Some(Vec::new()),

        bf::TAKE_INVESTIGATION_REWARD_REQ => {
            let id = bf::TakeInvestigationRewardReq::decode(body).map(|r| r.id).unwrap_or(0);
            if id != 0 {
                state.claimed_investigation_rewards.insert(id);
            }
            let out = vec![OutboundPacket::encode(
                bf::TAKE_INVESTIGATION_REWARD_RSP,
                &bf::TakeInvestigationRewardRsp { id, retcode: 0 },
            )];
            Some(out)
        }

        bf::TAKE_INVESTIGATION_TARGET_REWARD_REQ => {
            let quest_id = bf::TakeInvestigationTargetRewardReq::decode(body)
                .map(|r| r.quest_id)
                .unwrap_or(0);
            if quest_id != 0 {
                state.claimed_investigation_targets.insert(quest_id);
            }
            let out = vec![OutboundPacket::encode(
                bf::TAKE_INVESTIGATION_TARGET_REWARD_RSP,
                &bf::TakeInvestigationTargetRewardRsp { quest_id, retcode: 0 },
            )];
            Some(out)
        }

        bf::MARK_TARGET_INVESTIGATION_MONSTER_NOTIFY => {
            let _ = bf::MarkTargetInvestigationMonsterNotify::decode(body);
            Some(Vec::new())
        }

        bf::ADD_BLACKLIST_REQ => {
            let target_uid = bf::AddBlacklistReq::decode(body).map(|r| r.target_uid).unwrap_or(0);
            if target_uid != 0 && state.blacklist.len() < 128 {
                state.blacklist.insert(target_uid);
            }
            Some(vec![OutboundPacket::encode(
                bf::ADD_BLACKLIST_RSP,
                &bf::AddBlacklistRsp { retcode: 0 },
            )])
        }

        bf::REMOVE_BLACKLIST_REQ => {
            let target_uid = bf::RemoveBlacklistReq::decode(body).map(|r| r.target_uid).unwrap_or(0);
            state.blacklist.remove(&target_uid);
            Some(vec![OutboundPacket::encode(
                bf::REMOVE_BLACKLIST_RSP,
                &bf::RemoveBlacklistRsp { retcode: 0, target_uid },
            )])
        }

        bf::ASK_ADD_FRIEND_REQ => {
            let req = bf::AskAddFriendReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::ASK_ADD_FRIEND_RSP,
                &bf::AskAddFriendRsp {
                    retcode: 0,
                    param: 0,
                    target_uid: req.target_uid,
                },
            )])
        }

        bf::SET_FRIEND_ENTER_HOME_OPTION_REQ => {
            if let Ok(req) = bf::SetFriendEnterHomeOptionReq::decode(body) {
                state.friend_enter_home_option = req.option;
            }
            Some(Vec::new())
        }

        bf::HOME_GET_BLUEPRINT_SLOT_INFO_REQ => Some(vec![OutboundPacket::encode(
            bf::HOME_GET_BLUEPRINT_SLOT_INFO_RSP,
            &bf::HomeGetBlueprintSlotInfoRsp {
                retcode: 0,
                delete_slot_id_list: state.deleted_blueprint_slots.iter().copied().collect(),
            },
        )]),

        bf::HOMEWORLD_OPEN_BUILD_PAGE_REQ if body.is_empty() => Some(Vec::new()),

        bf::GET_CITY_REPUTATION_INFO_REQ => {
            let city_id = bf::GetCityReputationInfoReq::decode(body)
                .ok()
                .map(|r| r.city_id)
                .filter(|id| *id != 0)
                .or(state.reputation_dialogue_city)
                .unwrap_or(0);
            let resources = cn::profile_resources::loaded();
            let city = resources.as_deref().and_then(|resources| {
                resources
                    .reputation
                    .as_ref()?
                    .cities
                    .iter()
                    .find(|city| city.city_id == city_id)
            });
            Some(vec![city_reputation_packet(state, city, city_id, ctx.now_ms)])
        }

        bf::GET_CITY_REPUTATION_MAP_INFO_REQ => {
            let city_ids: Vec<u32> = cn::profile_resources::loaded()
                .and_then(|r| {
                    r.reputation
                        .as_ref()
                        .map(|rep| rep.cities.iter().map(|c| c.city_id).collect())
                })
                .unwrap_or_default();
            let reward_info_list = if city_ids.is_empty() {
                Vec::new()
            } else {
                vec![bf::CityReputationRewardInfo {
                    city_config_id_list: city_ids.clone(),
                    city_entry_id_list: city_ids,
                    reward_type: 0,
                }]
            };
            Some(vec![OutboundPacket::encode(
                bf::GET_CITY_REPUTATION_MAP_INFO_RSP,
                &bf::GetCityReputationMapInfoRsp {
                    reward_info_list,
                    is_open_city: true,
                    is_active_city: true,
                    retcode: 0,
                    is_enabled_city: true,
                },
            )])
        }

        bf::PLAYER_OFFERING_REQ => {
            let offering_id = bf::PlayerOfferingReq::decode(body).map(|r| r.offering_id).unwrap_or(0);
            let max_level = cn::profile_resources::loaded()
                .and_then(|res| res.offerings.get(&offering_id).copied())
                .unwrap_or(50);
            state.offerings_level.insert(offering_id, max_level);
            let level = max_level;
            let data = bf::PlayerOfferingData {
                is_first_interact: false,
                is_new_max_level: false,
                taken_level_reward_list: (1..=level).collect(),
                level,
                offering_id,
            };
            Some(vec![OutboundPacket::encode(
                bf::PLAYER_OFFERING_RSP,
                &bf::PlayerOfferingRsp {
                    item_list: Vec::new(),
                    retcode: 0,
                    offering_data: Some(data),
                },
            )])
        }

        bf::OFFERING_INTERACT_REQ => {
            let offering_id = bf::OfferingInteractReq::decode(body)
                .map(|r| r.offering_id)
                .unwrap_or(0);
            let max_level = cn::profile_resources::loaded()
                .and_then(|res| res.offerings.get(&offering_id).copied())
                .unwrap_or(50);
            let level = state.offerings_level.get(&offering_id).copied().unwrap_or(max_level);
            Some(vec![OutboundPacket::encode(
                bf::OFFERING_INTERACT_RSP,
                &bf::OfferingInteractRsp {
                    retcode: 0,
                    offering_data: Some(bf::PlayerOfferingData {
                        is_first_interact: false,
                        is_new_max_level: false,
                        taken_level_reward_list: (1..=level).collect(),
                        level,
                        offering_id,
                    }),
                },
            )])
        }

        bf::UNLOCK_PERSONAL_LINE_REQ => {
            let personal_line_id = bf::UnlockPersonalLineReq::decode(body)
                .map(|r| r.personal_line_id)
                .unwrap_or(0);
            if personal_line_id != 0 {
                state.unlocked_personal_lines.insert(personal_line_id);
            }
            let mut out = Vec::new();
            if let Some(res) = cn::profile_resources::loaded()
                && let Some(ext) = res.extended_gameplay.as_ref()
            {
                out.push(OutboundPacket::encode(
                    ef::PERSONAL_LINE_ALL_DATA_RSP,
                    &build_personal_line_all_data(ext),
                ));
            }
            out.push(OutboundPacket::encode(
                bf::UNLOCK_PERSONAL_LINE_RSP,
                &bf::UnlockPersonalLineRsp {
                    personal_line_id,
                    retcode: 0,
                },
            ));
            Some(out)
        }

        bf::GET_MAP_AREA_REQ => {
            let map_area_info_list = cn::profile_resources::loaded()
                .and_then(|res| res.world_map.as_ref().map(|wm| wm.area_snapshot()))
                .unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_MAP_AREA_RSP,
                &bf::GetMapAreaRsp {
                    map_area_info_list,
                    retcode: 0,
                },
            )])
        }

        bf::GET_MAP_MARK_TIPS_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_MAP_MARK_TIPS_RSP,
            &bf::GetMapMarkTipsRsp { retcode: 0 },
        )]),

        bf::GET_SCENE_NPC_POSITION_REQ => {
            let request = bf::GetSceneNpcPositionReq::decode(body).ok();
            let scene_id = request
                .as_ref()
                .map(|req| req.scene_id)
                .filter(|id| *id != 0)
                .unwrap_or(ctx.scene_id);
            let resources = cn::profile_resources::loaded();
            let points = resources
                .as_deref()
                .and_then(|profile| profile.npc_born.as_ref())
                .and_then(|born| born.npc_positions.get(&scene_id));
            let result = request.filter(|req| req.npc_id_list.len() <= 1024).zip(points);
            let retcode = i32::from(result.is_none());
            let npc_info_list = result
                .into_iter()
                .flat_map(|(req, points)| {
                    req.npc_id_list
                        .into_iter()
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .filter_map(move |npc_id| {
                            let &[axis_a, axis_b, axis_c] = points.get(&npc_id)?;
                            Some(bf::NpcPositionInfo {
                                npc_id,
                                pos: Some(cn::SceneVector { axis_a, axis_b, axis_c }),
                            })
                        })
                })
                .collect();
            Some(vec![OutboundPacket::encode(
                bf::GET_SCENE_NPC_POSITION_RSP,
                &bf::GetSceneNpcPositionRsp {
                    retcode,
                    scene_id,
                    npc_info_list,
                },
            )])
        }

        bf::GET_BLOSSOM_BRIEF_INFO_LIST_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_BLOSSOM_BRIEF_INFO_LIST_RSP,
            &bf::GetBlossomBriefInfoListRsp {
                retcode: 0,
                brief_info_list: blossom_brief_infos(state),
            },
        )]),

        ef::OPEN_BLOSSOM_CIRCLE_CAMP_GUIDE_NOTIFY => {
            if let Ok(req) = ef::OpenBlossomCircleCampGuideNotify::decode(body) {
                for camp in &mut state.active_blossoms {
                    if (req.refresh_id != 0 && camp.refresh_id == req.refresh_id)
                        || req.circle_camp_id_list.contains(&camp.circle_camp_id)
                    {
                        camp.is_guide_opened = true;
                    }
                }
            }
            Some(blossom_sync_packets(state))
        }

        bf::USE_ITEM_REQ => {
            let req = bf::UseItemReq::decode(body).unwrap_or_default();
            let item = ctx.inventory.get(&req.guid);
            let mut out = Vec::new();
            let mut retcode = 0;
            if let Some(item) = item
                && let Some(profile) = cn::profile_resources::loaded()
                && profile
                    .blossom_camps
                    .as_ref()
                    .and_then(|r| r.resin_exchange.as_ref())
                    .is_some_and(|rules| rules.refill_items.contains_key(&item.item_id))
            {
                match refill_blossom_resin(state, ctx, &profile, Some((item.item_id, req.count))) {
                    Ok(packets) => out.extend(packets),
                    Err(code) => retcode = code,
                }
            } else if let Some(item) = item
                && let Some(forge_id) = forge_blueprint(item.item_id)
            {
                match learn_forge_blueprint(state, item, forge_id, req.count) {
                    Ok(packets) => {
                        out.extend(packets);
                    }
                    Err(_) => {
                        retcode = -1;
                    }
                }
            }
            out.push(OutboundPacket::encode(
                bf::USE_ITEM_RSP,
                &bf::UseItemRsp {
                    option_idx_list: req.option_idx_list,
                    option_idx: req.option_idx,
                    item_id: item.map_or(0, |item| item.item_id),
                    target_guid: req.target_guid,
                    retcode,
                    guid: req.guid,
                },
            ));
            Some(out)
        }

        bf::DESTROY_MATERIAL_REQ => {
            let req = bf::DestroyMaterialReq::decode(body).unwrap_or_default();
            let mut deleted_guids = Vec::new();
            let mut updated_items = Vec::new();
            let mut mora_return: u32 = 0;
            for entry in &req.material_list {
                let Some(existing) = ctx.inventory.get(&entry.guid) else {
                    continue;
                };
                if let Some(mat) = existing.material.as_ref() {
                    let remove_cnt = entry.count.min(mat.count);
                    let remaining = mat.count.saturating_sub(remove_cnt);
                    mora_return = mora_return.saturating_add(remove_cnt.saturating_mul(100));
                    state.item_count_overrides.insert(existing.item_id, remaining);
                    if remaining == 0 {
                        state.deleted_item_guids.insert(entry.guid);
                        deleted_guids.push(entry.guid);
                    } else {
                        let mut updated = existing.clone();
                        if let Some(m) = updated.material.as_mut() {
                            m.count = remaining;
                        }
                        updated_items.push(updated);
                    }
                } else {
                    state.deleted_item_guids.insert(entry.guid);
                    deleted_guids.push(entry.guid);
                    mora_return = mora_return.saturating_add(420);
                }
            }
            let mora_id = cn::profile_resources::loaded()
                .map(|r| r.mora_item_id)
                .filter(|&id| id > 0)
                .unwrap_or(202);
            let mut item_id_list = Vec::new();
            let mut item_count_list = Vec::new();
            if mora_return > 0 {
                item_id_list.push(mora_id);
                item_count_list.push(mora_return);
            }
            let mut out = Vec::new();
            if !deleted_guids.is_empty() {
                out.push(OutboundPacket::encode(
                    cn::STORE_DELETE_NOTIFY,
                    &cn::StoreDelete {
                        store: 1,
                        guids: deleted_guids,
                    },
                ));
            }
            if !updated_items.is_empty() {
                out.push(OutboundPacket::encode(
                    cn::STORE_CHANGE_NOTIFY,
                    &cn::StoreChange {
                        store: 1,
                        items: updated_items,
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::DESTROY_MATERIAL_RSP,
                &bf::DestroyMaterialRsp {
                    item_count_list,
                    item_id_list,
                    retcode: 0,
                },
            ));
            Some(out)
        }

        bf::RELIQUARY_DECOMPOSE_REQ => {
            let reject = || {
                Some(vec![OutboundPacket::encode(
                    bf::RELIQUARY_DECOMPOSE_RSP,
                    &bf::ReliquaryDecomposeRsp {
                        retcode: -1,
                        guid_list: Vec::new(),
                    },
                )])
            };
            let req = match bf::ReliquaryDecomposeReq::decode(body) {
                Ok(req) => req,
                Err(_) => {
                    return reject();
                }
            };
            let resources = cn::profile_resources::loaded();
            let Some((gameplay, recipe)) =
                resources
                    .as_ref()
                    .and_then(|r| r.extended_gameplay.as_ref())
                    .and_then(|gameplay| {
                        gameplay
                            .reliquary_decomposes
                            .iter()
                            .find(|recipe| recipe.id == req.config_id)
                            .map(|recipe| (gameplay, recipe))
                    })
            else {
                return reject();
            };
            let mut seen = BTreeSet::new();
            if req.target_count == 0
                || recipe.need_count == 0
                || recipe.need_rank == 0
                || !recipe
                    .need_count
                    .checked_mul(req.target_count)
                    .is_some_and(|count| count <= recipe.max_inputs && count as usize == req.guid_list.len())
                || !req.guid_list.iter().all(|&guid| {
                    seen.insert(guid)
                        && !state.is_equip_locked(guid)
                        && ctx.inventory.get(&guid).is_some_and(|item| {
                            gameplay.reliquary_ranks.get(&item.item_id) == Some(&recipe.need_rank)
                                && item
                                    .equipment
                                    .as_ref()
                                    .is_some_and(|equipment| equipment.reliquary.is_some())
                        })
                })
            {
                return reject();
            }
            let count = req.target_count as usize;
            let mut created_guids = Vec::with_capacity(count);
            let mut created_items = Vec::with_capacity(count);
            let mut next_guid = state.next_crafted_guid;
            let mut rng = rand::rng();
            for _ in 0..count {
                while ctx.inventory.contains_key(&next_guid) || state.deleted_item_guids.contains(&next_guid) {
                    let Some(available) = next_guid.checked_add(1) else {
                        return reject();
                    };
                    next_guid = available;
                }
                let guid = next_guid;
                let Some(available) = next_guid.checked_add(1) else {
                    return reject();
                };
                next_guid = available;
                let Some(item) = roll_strongbox_reliquary(gameplay, recipe, guid, &mut rng) else {
                    return reject();
                };
                created_guids.push(guid);
                created_items.push(item);
            }
            state.next_crafted_guid = next_guid;
            let consumed_guids = req.guid_list;
            for guid in &consumed_guids {
                state.crafted_reliquaries.remove(guid);
            }
            state.deleted_item_guids.extend(consumed_guids.iter().copied());
            state
                .crafted_reliquaries
                .extend(created_items.iter().map(|item| (item.guid, item.clone())));
            let mut out = Vec::new();
            if !consumed_guids.is_empty() {
                out.push(OutboundPacket::encode(
                    cn::STORE_DELETE_NOTIFY,
                    &cn::StoreDelete {
                        store: 1,
                        guids: consumed_guids,
                    },
                ));
            }
            if !created_items.is_empty() {
                out.push(OutboundPacket::encode(
                    cn::STORE_CHANGE_NOTIFY,
                    &cn::StoreChange {
                        store: 1,
                        items: created_items,
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::RELIQUARY_DECOMPOSE_RSP,
                &bf::ReliquaryDecomposeRsp {
                    guid_list: created_guids,
                    retcode: 0,
                },
            ));
            Some(out)
        }

        bf::AVATAR_CHANGE_ANIM_HASH_REQ => {
            let req = bf::AvatarChangeAnimHashReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::AVATAR_CHANGE_ANIM_HASH_RSP,
                &bf::AvatarChangeAnimHashRsp {
                    retcode: 0,
                    avatar_guid: req.avatar_guid,
                    anim_hash: req.anim_hash,
                },
            )])
        }

        bf::GET_ONLINE_PLAYER_INFO_REQ => {
            let req = bf::GetOnlinePlayerInfoReq::decode(body).unwrap_or_default();
            let target_uid = if req.target_uid == 0 { ctx.uid } else { req.target_uid };
            let online = cn::profile_scene_players(
                target_uid,
                ctx.scene_id,
                ctx.avatar_id,
                [ctx.profile_picture_id, ctx.profile_frame_id, ctx.name_card_id],
            )
            .players
            .into_iter()
            .find_map(|p| p.online);
            Some(vec![OutboundPacket::encode(
                bf::GET_ONLINE_PLAYER_INFO_RSP,
                &bf::GetOnlinePlayerInfoRsp {
                    param: 0,
                    target_uid,
                    retcode: 0,
                    target_player_info: online,
                },
            )])
        }

        bf::GET_ALL_ACTIVATED_BARGAIN_DATA_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_ALL_ACTIVATED_BARGAIN_DATA_RSP,
            &bf::GetAllActivatedBargainDataRsp { retcode: 0 },
        )]),

        bf::GET_BATTLE_PASS_PRODUCT_REQ => {
            let req = bf::GetBattlePassProductReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_BATTLE_PASS_PRODUCT_RSP,
                &bf::GetBattlePassProductRsp {
                    retcode: 0,
                    product_id: String::new(),
                    schedule_id: 0,
                    price_tier: String::new(),
                    pass_product_id: req.pass_product_id,
                },
            )])
        }

        bf::CHANGE_MAIL_STAR_NOTIFY => Some(Vec::new()),

        bf::OFFERING_UNLOCK_REQ => {
            let offering_id = bf::OfferingUnlockReq::decode(body).map(|r| r.offering_id).unwrap_or(0);
            let max_level = cn::profile_resources::loaded()
                .and_then(|res| res.offerings.get(&offering_id).copied())
                .unwrap_or(50);
            let level = *state.offerings_level.entry(offering_id).or_insert(max_level);
            let data = bf::PlayerOfferingData {
                is_first_interact: false,
                is_new_max_level: false,
                taken_level_reward_list: (1..=level).collect(),
                level,
                offering_id,
            };
            Some(vec![
                OutboundPacket::encode(
                    bf::PLAYER_OFFERING_DATA_NOTIFY,
                    &bf::PlayerOfferingDataNotify {
                        offering_data_list: vec![data.clone()],
                    },
                ),
                OutboundPacket::encode(
                    bf::OFFERING_UNLOCK_RSP,
                    &bf::OfferingUnlockRsp {
                        retcode: 0,
                        offering_data: Some(data),
                    },
                ),
            ])
        }

        bf::OFFERING_REQ => {
            let offering_id = bf::OfferingReq::decode(body).map(|r| r.offering_id).unwrap_or(0);
            let max_level = cn::profile_resources::loaded()
                .and_then(|res| res.offerings.get(&offering_id).copied())
                .unwrap_or(50);
            let entry = state.offerings_level.entry(offering_id).or_insert(0);
            *entry = (*entry).saturating_add(1).min(max_level);
            let level = *entry;
            let data = bf::PlayerOfferingData {
                is_first_interact: false,
                is_new_max_level: level >= max_level,
                taken_level_reward_list: (1..=level).collect(),
                level,
                offering_id,
            };
            Some(vec![
                OutboundPacket::encode(
                    bf::PLAYER_OFFERING_DATA_NOTIFY,
                    &bf::PlayerOfferingDataNotify {
                        offering_data_list: vec![data],
                    },
                ),
                OutboundPacket::encode(
                    bf::OFFERING_RSP,
                    &bf::OfferingRsp {
                        item_list: Vec::new(),
                        retcode: 0,
                        offering_id,
                    },
                ),
            ])
        }

        bf::OFFERING_FINISH_REQ | bf::OFFERING_WATCHER_ID_REQ => Some(Vec::new()),

        bf::ANECDOTE_REQ | bf::ANECDOTE_GET_DATA_REQ => {
            let res = cn::profile_resources::loaded();
            let areas = res
                .as_deref()
                .and_then(|r| r.anecdotes.as_ref().map(|a| a.area_ids.clone()))
                .unwrap_or_default();
            let infos: Vec<bf::AnecdoteInfo> = res
                .as_deref()
                .and_then(|r| r.anecdotes.as_ref())
                .map(|anec| {
                    anec.anecdotes
                        .iter()
                        .map(|a| bf::AnecdoteInfo {
                            id: a.id,
                            finish_count: 1,
                            state: 2,
                        })
                        .collect()
                })
                .unwrap_or_default();
            let completed: Vec<u32> = infos.iter().map(|i| i.id).collect();
            Some(vec![OutboundPacket::encode(
                bf::ANECDOTE_GET_DATA_RSP,
                &bf::AnecdoteGetDataRsp {
                    anecdote_info_list: infos,
                    anecdote_wish_info: Some(bf::AnecdoteWishInfo {
                        anecdote_entry_id: state.anecdote_wished_npc,
                        anecdote_config_id: 0,
                    }),
                    anecdote_area_info: Some(bf::AnecdoteAreaInfo {
                        unlock_area_list: areas,
                    }),
                    retcode: 0,
                    anecdote_reward_info: Some(bf::AnecdoteRewardInfo {
                        progress: completed.len() as u32,
                        completed_anecdote_id_list: completed,
                        entry_id: 1,
                        is_finished: true,
                        reward_index: state.anecdote_claimed_rewards.len() as u32,
                        is_reward_taken: state
                            .anecdote_claimed_rewards
                            .contains(&(state.anecdote_claimed_rewards.len() as u32)),
                        reward_id: (state.anecdote_claimed_rewards.len() as u32).saturating_add(1),
                    }),
                },
            )])
        }

        bf::ANECDOTE_CAN_WISH_REQ => {
            let npc_id = bf::AnecdoteCanWishReq::decode(body).map(|r| r.npc_id).unwrap_or(0);
            Some(vec![OutboundPacket::encode(
                bf::ANECDOTE_CAN_WISH_RSP,
                &bf::AnecdoteCanWishRsp {
                    npc_id,
                    retcode: 0,
                    is_wish_available: true,
                },
            )])
        }

        bf::ANECDOTE_MAKE_WISH_REQ => {
            let npc_id = bf::AnecdoteMakeWishReq::decode(body).map(|r| r.player_uid).unwrap_or(0);
            state.anecdote_wished_npc = npc_id;
            Some(vec![
                OutboundPacket::encode(
                    bf::ANECDOTE_WISH_INFO_UPDATE_NOTIFY,
                    &bf::AnecdoteWishInfoUpdateNotify {
                        anecdote_wish_info: Some(bf::AnecdoteWishInfo {
                            anecdote_entry_id: npc_id,
                            anecdote_config_id: 0,
                        }),
                    },
                ),
                OutboundPacket::encode(
                    bf::ANECDOTE_MAKE_WISH_RSP,
                    &bf::AnecdoteMakeWishRsp { retcode: 0, npc_id },
                ),
            ])
        }

        bf::ANECDOTE_CONFLICT_INFO_REQ => Some(vec![OutboundPacket::encode(
            bf::ANECDOTE_CONFLICT_INFO_RSP,
            &bf::AnecdoteConflictInfoRsp { npc_id: 0, retcode: 0 },
        )]),

        bf::ANECDOTE_FINISH_REQ => {
            let anecdote_id = bf::AnecdoteFinishReq::decode(body).map(|r| r.anecdote_id).unwrap_or(0);
            if anecdote_id != 0 {
                state.anecdote_finished.insert(anecdote_id);
            }
            Some(vec![
                OutboundPacket::encode(
                    bf::ANECDOTE_FINISH_NOTIFY,
                    &bf::AnecdoteFinishNotify {
                        anecdote_finish_info_list: vec![bf::AnecdoteFinishInfo { anecdote_id }],
                    },
                ),
                OutboundPacket::encode(
                    bf::ANECDOTE_FINISH_RSP,
                    &bf::AnecdoteFinishRsp {
                        anecdote_id,
                        retcode: 0,
                    },
                ),
            ])
        }

        bf::ANECDOTE_TAKE_REWARD_REQ => {
            let claimed_idx = bf::AnecdoteTakeRewardReq::decode(body)
                .map(|r| r.reward_index)
                .unwrap_or(0);
            state.anecdote_claimed_rewards.insert(claimed_idx);
            let loaded = cn::profile_resources::loaded();
            let completed: Vec<u32> = loaded
                .as_deref()
                .and_then(|r| r.anecdotes.as_ref())
                .map(|a| a.anecdotes.iter().map(|e| e.id).collect())
                .filter(|v: &Vec<u32>| !v.is_empty())
                .unwrap_or_else(|| state.anecdote_finished.iter().copied().collect());
            Some(vec![OutboundPacket::encode(
                bf::ANECDOTE_REWARD_INFO_UPDATE_NOTIFY,
                &bf::AnecdoteRewardInfoUpdateNotify {
                    anecdote_reward_info: Some(bf::AnecdoteRewardInfo {
                        progress: completed.len() as u32,
                        completed_anecdote_id_list: completed,
                        entry_id: 1,
                        is_finished: true,
                        reward_index: state.anecdote_claimed_rewards.len() as u32,
                        is_reward_taken: true,
                        reward_id: claimed_idx.saturating_add(1),
                    }),
                },
            )])
        }

        bf::ANECDOTE_NPC_ID_REQ => Some(Vec::new()),

        bf::TAKE_BATTLE_PASS_MISSION_POINT_REQ => {
            let req = bf::TakeBattlePassMissionPointReq::decode(body).unwrap_or_default();
            let mut updated_missions = Vec::new();
            for &mid in &req.mission_id_list {
                state.battle_pass_claimed_missions.insert(mid);
                state.battle_pass_point = state.battle_pass_point.saturating_add(1000);
                while state.battle_pass_point >= 1000 && state.battle_pass_level < 50 {
                    state.battle_pass_point -= 1000;
                    state.battle_pass_level += 1;
                }
                updated_missions.push(cn::availability::PassMission {
                    cur_progress: 1,
                    mission_id: mid,
                    reward_battle_pass_point: 1000,
                    total_progress: 1,
                    mission_type: 1,
                    mission_status: 3,
                });
            }
            let mut out = Vec::new();
            if !updated_missions.is_empty() {
                out.push(OutboundPacket::encode(
                    bf::BATTLE_PASS_MISSION_UPDATE_NOTIFY,
                    &bf::BattlePassMissionUpdateNotify {
                        mission_list: updated_missions,
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::TAKE_BATTLE_PASS_MISSION_POINT_RSP,
                &bf::TakeBattlePassMissionPointRsp {
                    mission_id_list: req.mission_id_list,
                    retcode: 0,
                },
            ));
            Some(out)
        }

        bf::TAKE_BATTLE_PASS_REWARD_REQ => {
            let req = bf::TakeBattlePassRewardReq::decode(body).unwrap_or_default();
            let bp = cn::profile_resources::loaded().and_then(|r| r.battle_pass.clone());
            let mut granted_totals: BTreeMap<u32, u32> = BTreeMap::new();
            let resolve_plan = |raw_plan: u32, cur_plan: u32| -> u32 {
                if raw_plan == 0 {
                    return cur_plan.max(1);
                }
                if let Some(ref b) = bp
                    && let Some(d) = b
                        .plan_details
                        .iter()
                        .find(|d| d.option_id == raw_plan || d.plan_id == raw_plan)
                {
                    return d.plan_id;
                }
                raw_plan
            };
            let mut collect_slots = |taken_set: &mut BTreeSet<(u32, u32, u32)>,
                                     plan_idx: u32,
                                     unlock_status: u32,
                                     level: u32,
                                     reward_id: u32| {
                let Some(ref b) = bp else { return };
                let Some(lv_row) = b
                    .rewards
                    .iter()
                    .find(|r| r.index_id == plan_idx && r.level == level)
                    .or_else(|| b.rewards.iter().find(|r| r.index_id == 1 && r.level == level))
                else {
                    return;
                };
                let slots = if unlock_status == 1 {
                    &lv_row.free_rewards
                } else {
                    &lv_row.paid_rewards
                };
                for slot in slots {
                    if reward_id != 0 && slot.reward_id != reward_id {
                        continue;
                    }
                    if taken_set.insert((unlock_status, level, slot.reward_id)) {
                        for &[item_id, count] in &slot.items {
                            if item_id > 0 && count > 0 {
                                *granted_totals.entry(item_id).or_insert(0) =
                                    granted_totals.get(&item_id).copied().unwrap_or(0).saturating_add(count);
                            }
                        }
                    }
                }
            };

            for opt in &req.take_option_list {
                if opt.battle_pass_plan > 0 {
                    state.battle_pass_plan = resolve_plan(opt.battle_pass_plan, state.battle_pass_plan);
                }
                let active_plan = state.battle_pass_plan.max(1);
                if let Some(tag) = opt.tag.as_ref() {
                    if tag.level == 0 {
                        for lv in 1..=state.battle_pass_level {
                            collect_slots(&mut state.battle_pass_taken_rewards, active_plan, 1, lv, 0);
                            collect_slots(&mut state.battle_pass_taken_rewards, active_plan, 2, lv, 0);
                        }
                    } else {
                        let status = tag.unlock_status.max(1);
                        collect_slots(
                            &mut state.battle_pass_taken_rewards,
                            active_plan,
                            status,
                            tag.level,
                            tag.reward_id,
                        );
                        state
                            .battle_pass_taken_rewards
                            .insert((status, tag.level, tag.reward_id));
                    }
                }
            }

            let mut store_changes = Vec::new();
            let mut granted_items = Vec::new();
            for (item_id, count) in granted_totals {
                if let Some(store_item) = grant_bag_material(state, ctx, item_id, count) {
                    store_changes.push(store_item);
                }
                granted_items.push(bf::ItemParam { item_id, count });
            }
            let now = (ctx.now_ms / 1000) as u32;
            let taken: Vec<(u32, u32, u32)> = state.battle_pass_taken_rewards.iter().copied().collect();
            let mut out = Vec::new();
            if !store_changes.is_empty() {
                out.push(OutboundPacket::encode(
                    cn::STORE_CHANGE_NOTIFY,
                    &cn::StoreChange {
                        store: 1,
                        items: store_changes,
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                cn::availability::PASS_SCHEDULE_UPDATE,
                &cn::availability::pass_schedule_update(
                    now.saturating_sub(86_400),
                    now.saturating_add(366 * 86_400),
                    state.battle_pass_plan,
                    state.battle_pass_level,
                    state.battle_pass_point,
                    &taken,
                ),
            ));
            out.push(OutboundPacket::encode(
                bf::TAKE_BATTLE_PASS_REWARD_RSP,
                &bf::TakeBattlePassRewardRsp {
                    retcode: 0,
                    take_option_list: req.take_option_list,
                    item_list: granted_items,
                },
            ));
            Some(out)
        }

        bf::BUY_LEVEL_REQ | bf::BUY_BATTLE_PASS_LEVEL_REQ => {
            let buy_level = if cmd_id == bf::BUY_BATTLE_PASS_LEVEL_REQ {
                bf::BuyBattlePassLevelReq::decode(body).ok()?.buy_level
            } else {
                bf::BuyLevelReq::decode(body).ok()?.buy_level
            };
            state.battle_pass_level = state.battle_pass_level.saturating_add(buy_level).min(50);
            let now = (ctx.now_ms / 1000) as u32;
            let taken: Vec<(u32, u32, u32)> = state.battle_pass_taken_rewards.iter().copied().collect();
            let mut out = Vec::new();
            if cmd_id == bf::BUY_BATTLE_PASS_LEVEL_REQ {
                out.push(OutboundPacket::encode(
                    bf::BUY_BATTLE_PASS_LEVEL_RSP,
                    &bf::BuyBattlePassLevelRsp { retcode: 0, buy_level },
                ));
            }
            out.push(OutboundPacket::encode(
                cn::availability::PASS_ALL,
                &cn::availability::pass_with_state(
                    now.saturating_sub(86_400),
                    now.saturating_add(366 * 86_400),
                    state.battle_pass_plan,
                    state.battle_pass_level,
                    state.battle_pass_point,
                    &taken,
                ),
            ));
            Some(out)
        }

        bf::BATTLE_PASS_PURCHASE_REQ => {
            let bp_id = bf::BattlePassPurchaseReq::decode(body)
                .map(|r| r.battle_pass_id)
                .unwrap_or(1);
            let schedule_id = cn::profile_resources::loaded()
                .and_then(|r| r.battle_pass.as_ref().map(|b| b.schedule_id))
                .unwrap_or(0);
            Some(vec![OutboundPacket::encode(
                bf::BATTLE_PASS_BUY_SUCCESS_NOTIFY,
                &bf::BattlePassBuySuccessNotify {
                    battle_pass_id: bp_id,
                    item_list: Vec::new(),
                    pass_success_id: bp_id,
                    schedule_id,
                },
            )])
        }

        bf::BATTLE_PASS_SET_REWARD_PLAN_REQ => {
            let req = bf::BattlePassSetRewardPlanReq::decode(body).unwrap_or_default();
            if req.battle_pass_plan > 0 {
                let resolved_plan = cn::profile_resources::loaded()
                    .and_then(|r| r.battle_pass.as_ref().cloned())
                    .and_then(|bp| {
                        bp.plan_details
                            .iter()
                            .find(|d| d.option_id == req.battle_pass_plan || d.plan_id == req.battle_pass_plan)
                            .map(|d| d.plan_id)
                    })
                    .unwrap_or(req.battle_pass_plan);
                state.battle_pass_plan = resolved_plan.clamp(1, 4);
            }
            let now = (ctx.now_ms / 1000) as u32;
            let taken: Vec<(u32, u32, u32)> = state.battle_pass_taken_rewards.iter().copied().collect();
            let affected_tiers: Vec<u32> = (1..=50).collect();
            Some(vec![
                OutboundPacket::encode(
                    cn::availability::PASS_SCHEDULE_UPDATE,
                    &cn::availability::pass_schedule_update(
                        now.saturating_sub(86_400),
                        now.saturating_add(366 * 86_400),
                        state.battle_pass_plan,
                        state.battle_pass_level,
                        state.battle_pass_point,
                        &taken,
                    ),
                ),
                OutboundPacket::encode(
                    bf::BATTLE_PASS_SET_REWARD_PLAN_RSP,
                    &bf::BattlePassSetRewardPlanRsp {
                        battle_pass_plan: state.battle_pass_plan,
                        have_cur_schedule: true,
                        affected_tier_id_list: affected_tiers,
                        retcode: 0,
                        is_reward_taken: true,
                    },
                ),
            ])
        }

        bf::REPUTATION_REQ => {
            let req = bf::ReputationReq::decode(body).ok();
            let city_id = req
                .as_ref()
                .map(|req| req.city_id)
                .filter(|id| *id != 0)
                .or(state.reputation_dialogue_city)
                .unwrap_or(0);
            let supported = cn::profile_resources::loaded().is_some_and(|res| {
                res.reputation
                    .as_ref()
                    .is_some_and(|rep| rep.cities.iter().any(|city| city.city_id == city_id))
            });
            Some(vec![OutboundPacket::encode(
                bf::REPUTATION_RSP,
                &bf::ReputationRsp {
                    retcode: if supported { 0 } else { -1 },
                    city_id,
                    request_id: 0,
                },
            )])
        }

        bf::REPUTATION_REFRESH_REQ | bf::REPUTATION_SELECT_REQ | bf::REPUTATION_CITY_ID_REQ => {
            let mut out = Vec::new();
            if let Some(rep) = cn::profile_resources::loaded().and_then(|r| r.reputation.clone()) {
                if !rep.cities.is_empty() {
                    out.push(OutboundPacket::encode(
                        bf::CITY_REPUTATION_DATA_NOTIFY,
                        &bf::CityReputationDataNotify {
                            simple_info_list: rep
                                .cities
                                .iter()
                                .map(|c| bf::CityReputationSimpleInfo {
                                    level: c.max_level.max(1),
                                    city_id: c.city_id,
                                })
                                .collect(),
                        },
                    ));
                }
                if !rep.tribal_ids.is_empty() {
                    out.push(OutboundPacket::encode(
                        bf::REPUTATION_BRIEF_NOTIFY,
                        &bf::ReputationBriefNotify {
                            reputation_id_list: rep.tribal_ids,
                        },
                    ));
                }
            }
            Some(out)
        }

        bf::SELECT_WORKTOP_OPTION_REQ => {
            let req = bf::SelectWorktopOptionReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::SELECT_WORKTOP_OPTION_RSP,
                &bf::SelectWorktopOptionRsp {
                    option_id: req.option_id,
                    gadget_entity_id: req.gadget_entity_id,
                    retcode: 0,
                },
            )])
        }

        bf::AVATAR_EXPEDITION_ALL_DATA_REQ => {
            let open_expedition_list: Vec<u32> = cn::profile_resources::loaded()
                .and_then(|res| res.expeditions.as_ref().map(|e| e.open_ids.clone()))
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| vec![101, 102, 103, 104, 105, 106, 201, 202, 203, 204, 205, 206]);
            Some(vec![OutboundPacket::encode(
                bf::AVATAR_EXPEDITION_ALL_DATA_RSP,
                &bf::AvatarExpeditionAllDataRsp {
                    open_expedition_list,
                    expedition_info_map: state.expeditions.clone(),
                    expedition_count_limit: 5,
                    retcode: 0,
                },
            )])
        }

        bf::AVATAR_EXPEDITION_START_REQ => {
            let req = bf::AvatarExpeditionStartReq::decode(body).unwrap_or_default();
            let now_s = (ctx.now_ms / 1000) as u32;
            for info in req.basic_info_list {
                if info.avatar_guid != 0 && info.exp_id != 0 {
                    state.expeditions.insert(
                        info.avatar_guid,
                        bf::AvatarExpeditionInfo {
                            exp_id: info.exp_id,
                            shorten_ratio: info.shorten_ratio,
                            state: bf::AVATAR_EXPEDITION_FINISH_WAIT_REWARD,
                            hour_time: info.hour_time.max(4),
                            start_time: now_s.saturating_sub(info.hour_time.max(4) * 3600),
                        },
                    );
                }
            }
            Some(vec![
                OutboundPacket::encode(
                    bf::AVATAR_EXPEDITION_DATA_NOTIFY,
                    &bf::AvatarExpeditionDataNotify {
                        expedition_info_map: state.expeditions.clone(),
                    },
                ),
                OutboundPacket::encode(
                    bf::AVATAR_EXPEDITION_START_RSP,
                    &bf::AvatarExpeditionStartRsp {
                        expedition_info_map: state.expeditions.clone(),
                        retcode: 0,
                    },
                ),
            ])
        }

        bf::AVATAR_EXPEDITION_CALL_BACK_REQ => {
            let req = bf::AvatarExpeditionCallBackReq::decode(body).unwrap_or_default();
            for guid in req.avatar_guid {
                state.expeditions.remove(&guid);
            }
            Some(vec![OutboundPacket::encode(
                bf::AVATAR_EXPEDITION_CALL_BACK_RSP,
                &bf::AvatarExpeditionCallBackRsp {
                    retcode: 0,
                    expedition_info_map: state.expeditions.clone(),
                },
            )])
        }

        bf::AVATAR_EXPEDITION_GET_REWARD_REQ => {
            let result = bf::AvatarExpeditionGetRewardReq::decode(body)
                .map_err(|_| String::new())
                .and_then(|req| {
                    let resources = cn::profile_resources::loaded().ok_or("")?;
                    let profile = resources.expeditions.as_ref().ok_or("")?;
                    claim_expeditions(state, ctx, profile, &req, |item| {
                        if item == resources.mora_item_id {
                            Some(u32::MAX)
                        } else {
                            astralia_protocol::resource::catalogs::items::profile_stack_limit(item)
                        }
                    })
                });
            let mut out = Vec::new();
            let (retcode, expedition_reward_list) = match result {
                Ok((rewards, items)) => {
                    out.push(OutboundPacket::encode(
                        cn::STORE_CHANGE_NOTIFY,
                        &cn::StoreChange { store: 1, items },
                    ));
                    (0, rewards)
                }
                Err(_) => (-1, Vec::new()),
            };
            out.push(OutboundPacket::encode(
                bf::AVATAR_EXPEDITION_GET_REWARD_RSP,
                &bf::AvatarExpeditionGetRewardRsp {
                    expedition_info_map: state.expeditions.clone(),
                    expedition_reward_list,
                    retcode,
                },
            ));
            Some(out)
        }

        bf::AVATAR_DIE_ANIMATION_END_REQ => {
            let req = bf::AvatarDieAnimationEndReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::AVATAR_DIE_ANIMATION_END_RSP,
                &bf::AvatarDieAnimationEndRsp {
                    die_guid: req.die_guid,
                    skill_id: req.skill_id,
                    retcode: 0,
                },
            )])
        }

        bf::AVATAR_EXTRA_LEVEL_UPGRADE_REQ => {
            let req = bf::AvatarExtraLevelUpgradeReq::decode(body).unwrap_or_default();
            let prop_level = astralia_protocol::values::PROP_AVATAR_LEVEL;
            let avatar_id = state
                .avatars
                .values()
                .find(|a| a.guid == req.avatar_guid)
                .map(|a| a.avatar_id);
            let old_level = avatar_id
                .and_then(|id| state.avatar_extra_levels.get(&id).copied())
                .or_else(|| avatar_id.and_then(|id| state.avatar_levels.get(&id).copied()))
                .unwrap_or(90);
            let cur_level = req.require_level.max(old_level.saturating_add(5)).clamp(95, 100);
            if let Some(id) = avatar_id {
                state.avatar_extra_levels.insert(id, cur_level);
                state.avatar_levels.insert(id, cur_level);
                if let Some(av) = state.avatars.get_mut(&id) {
                    av.properties.insert(
                        prop_level,
                        cn::PlayerProperty {
                            kind: prop_level,
                            integer: i64::from(cur_level),
                            value: i64::from(cur_level),
                        },
                    );
                }
            }
            let entity_id = ctx.avatar_entities.get(&req.avatar_guid).copied().unwrap_or(0);
            let mut prop_map = HashMap::new();
            prop_map.insert(prop_level, i64::from(cur_level));
            Some(vec![
                OutboundPacket::encode(
                    bf::AVATAR_EXTRA_LEVEL_NOTIFY,
                    &bf::AvatarExtraLevelNotify {
                        extra_level: cur_level,
                        avatar_guid: req.avatar_guid,
                        entity_id,
                    },
                ),
                OutboundPacket::encode(
                    bf::AVATAR_PROP_NOTIFY,
                    &bf::AvatarPropNotify {
                        avatar_guid: req.avatar_guid,
                        prop_map,
                    },
                ),
                OutboundPacket::encode(
                    bf::AVATAR_EXTRA_LEVEL_UPGRADE_RSP,
                    &bf::AvatarExtraLevelUpgradeRsp {
                        avatar_guid: req.avatar_guid,
                        cur_level,
                        retcode: 0,
                        old_level,
                    },
                ),
            ])
        }

        bf::UNLOCK_MAP_LAYER_GROUP_REQ | bf::ENTER_MAP_LAYER_REQ => {
            let group = cmd_id == bf::UNLOCK_MAP_LAYER_GROUP_REQ;
            let id = if group {
                bf::UnlockMapLayerGroupReq::decode(body).ok()?.group_id
            } else {
                bf::EnterMapLayerReq::decode(body).ok()?.map_layer_id
            };
            let resources = cn::profile_resources::loaded()?;
            let map = resources.world_map.as_ref()?;
            let Some(owner) = map.world_scenes.iter().find(|scene| {
                if group {
                    scene.map_layer_groups.contains(&id)
                } else if id == 0 {
                    scene.scene_id == ctx.scene_id
                } else {
                    scene.map_layer_configs.contains(&id)
                }
            }) else {
                return Some(Vec::new());
            };
            let mut packets = Vec::new();
            if group {
                packets.push(OutboundPacket::encode(cn::maps::WORLD_NOTIFY, &cn::maps::world()));
            }
            if owner.scene_id == ctx.scene_id {
                packets.push(OutboundPacket::encode(
                    cn::maps::SCENE_NOTIFY,
                    &cn::maps::scene_notify(ctx.scene_id),
                ));
            }
            let request = cn::maps::PointRequest {
                scene: owner.scene_id,
                uid: ctx.uid,
                relogin: false,
            };
            let snapshot = cn::maps::points(ctx.uid, request);
            packets.push(OutboundPacket::encode(cn::maps::POINT_RSP, &snapshot));
            if let Some(delta) = snapshot.visibility_update() {
                packets.push(OutboundPacket::encode(bf::SCENE_POINT_UNLOCK_NOTIFY, &delta));
            }
            Some(packets)
        }

        bf::GET_PLAYER_FRIEND_BRIEF_REQ => {
            let req = bf::GetPlayerFriendBriefReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_PLAYER_FRIEND_BRIEF_RSP,
                &bf::GetPlayerFriendBriefRsp {
                    retcode: 0,
                    param: req.param,
                },
            )])
        }

        bf::PROFILE_PICTURE_CHANGE_REQ => Some(vec![OutboundPacket::encode(
            bf::PROFILE_PICTURE_RSP,
            &bf::ProfilePictureRsp { retcode: 0 },
        )]),

        bf::PLAYER_PROFILE_REQ | bf::PLAYER_PROFILE_MENU_REQ => Some(Vec::new()),

        bf::COMBINE_REQ if is_resin_combine(&body) => {
            let req = bf::CombineReq::decode(body).unwrap_or_default();
            Some(
                combine_resin(state, ctx, &req)
                    .unwrap_or_else(|response| vec![OutboundPacket::encode(bf::COMBINE_RSP, &response)]),
            )
        }

        bf::BUY_RESIN_REQ => {
            let result = cn::profile_resources::loaded()
                .ok_or(803)
                .and_then(|profile| refill_blossom_resin(state, ctx, &profile, None));
            let (retcode, mut out) = match result {
                Ok(packets) => (0, packets),
                Err(code) => (code, Vec::new()),
            };
            let cur_value = blossom_resin_property(state, ctx.now_ms).map_or(0, |value| value.value as u32);
            out.push(OutboundPacket::encode(
                bf::BUY_RESIN_RSP,
                &bf::BuyResinRsp { retcode, cur_value },
            ));
            Some(out)
        }

        bf::DROP_ITEM_REQ => {
            let req = bf::DropItemReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::DROP_ITEM_RSP,
                &bf::DropItemRsp {
                    retcode: 0,
                    store_type: req.store_type,
                    guid: req.guid,
                },
            )])
        }

        bf::BONUS_ACTIVITY_INFO_REQ => Some(vec![OutboundPacket::encode(
            bf::BONUS_ACTIVITY_INFO_RSP,
            &bf::BonusActivityInfoRsp { retcode: 0 },
        )]),

        bf::LEVELUP_CITY_REQ => {
            let req = bf::LevelupCityReq::decode(body).unwrap_or_default();
            let entry = state.city_levels.entry(req.area_id).or_insert(1);
            *entry = (*entry).saturating_add(1).min(10);
            let level = *entry;
            Some(vec![OutboundPacket::encode(
                bf::LEVELUP_CITY_RSP,
                &bf::LevelupCityRsp {
                    city_info: Some(bf::CityInfo {
                        city_id: req.area_id,
                        level,
                        crystal_num: 0,
                    }),
                    retcode: 0,
                    area_id: req.area_id,
                    scene_id: req.scene_id,
                },
            )])
        }

        bf::TAKE_CITY_REPUTATION_LEVEL_REWARD_REQ => {
            let req = bf::TakeCityReputationLevelRewardReq::decode(body).unwrap_or_default();
            let claim = claim_city_rewards(state, ctx, req.city_id, CityRewardKind::Level, &[req.level]);
            let retcode = i32::from(claim.is_none());
            let (item_list, mut packets) = claim.unwrap_or_default();
            packets.push(OutboundPacket::encode(
                bf::TAKE_CITY_REPUTATION_LEVEL_REWARD_RSP,
                &bf::TakeCityReputationLevelRewardRsp {
                    city_id: req.city_id,
                    item_list,
                    level: req.level,
                    retcode,
                },
            ));
            Some(packets)
        }

        bf::TAKE_CITY_REPUTATION_EXPLORE_REWARD_REQ => {
            let req = bf::TakeCityReputationExploreRewardReq::decode(body).unwrap_or_default();
            let claim = claim_city_rewards(
                state,
                ctx,
                req.city_id,
                CityRewardKind::Exploration,
                &req.explore_id_list,
            );
            let retcode = i32::from(claim.is_none());
            let (item_list, mut packets) = claim.unwrap_or_default();
            packets.push(OutboundPacket::encode(
                bf::TAKE_CITY_REPUTATION_EXPLORE_REWARD_RSP,
                &bf::TakeCityReputationExploreRewardRsp {
                    city_id: req.city_id,
                    retcode,
                    item_list,
                    explore_id_list: req.explore_id_list,
                },
            ));
            Some(packets)
        }

        bf::TAKE_CITY_REPUTATION_PARENT_QUEST_REQ => {
            let req = bf::TakeCityReputationParentQuestReq::decode(body).unwrap_or_default();
            let claim = claim_city_rewards(state, ctx, req.city_id, CityRewardKind::Quest, &req.parent_quest_list);
            let retcode = i32::from(claim.is_none());
            let (item_list, mut packets) = claim.unwrap_or_default();
            packets.push(OutboundPacket::encode(
                bf::TAKE_CITY_REPUTATION_PARENT_QUEST_RSP,
                &bf::TakeCityReputationParentQuestRsp {
                    item_list,
                    city_id: req.city_id,
                    parent_quest_list: req.parent_quest_list,
                    retcode,
                },
            ));
            Some(packets)
        }

        bf::ACCEPT_CITY_REPUTATION_REQUEST_REQ => {
            let req = bf::AcceptCityReputationRequestReq::decode(body).unwrap_or_default();
            let valid = profile_reputation_city(req.city_id)
                .is_some_and(|city| city.requests.iter().any(|request| request.request_id == req.request_id));
            if valid {
                state
                    .accepted_reputation_requests
                    .entry(req.city_id)
                    .or_default()
                    .insert(req.request_id);
            }
            Some(vec![OutboundPacket::encode(
                bf::ACCEPT_CITY_REPUTATION_REQUEST_RSP,
                &bf::AcceptCityReputationRequestRsp {
                    retcode: i32::from(!valid),
                    config_id: req.request_id,
                    accept_config_id: req.city_id,
                },
            )])
        }

        bf::CANCEL_CITY_REPUTATION_REQUEST_REQ => {
            let req = bf::CancelCityReputationRequestReq::decode(body).unwrap_or_default();
            let valid = state
                .accepted_reputation_requests
                .get_mut(&req.city_id)
                .is_some_and(|requests| requests.remove(&req.request_id));
            Some(vec![OutboundPacket::encode(
                bf::CANCEL_CITY_REPUTATION_REQUEST_RSP,
                &bf::CancelCityReputationRequestRsp {
                    config_id: req.request_id,
                    city_id: req.city_id,
                    retcode: i32::from(!valid),
                },
            )])
        }

        bf::GET_CITY_HUNTING_OFFER_REQ => {
            let req = bf::GetCityHuntingOfferReq::decode(body).unwrap_or_default();
            let now_s = (ctx.now_ms / 1000) as u32;
            let hunting_offer_list: Vec<bf::HuntingOfferData> = cn::profile_resources::loaded()
                .and_then(|r| r.extended_gameplay.as_ref().cloned())
                .map(|eg| {
                    eg.hunting_offers
                        .iter()
                        .filter(|h| req.city_id == 0 || h.city_id == req.city_id)
                        .take(3)
                        .map(|h| bf::HuntingOfferData {
                            city_id: h.city_id,
                            hunting_pair: Some(bf::HuntingPair {
                                monster_config_id: h.region_id,
                                refresh_id: h.refresh_id,
                            }),
                            state: 1,
                        })
                        .collect()
                })
                .unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_CITY_HUNTING_OFFER_RSP,
                &bf::GetCityHuntingOfferRsp {
                    city_id: req.city_id,
                    retcode: 0,
                    hunting_offer_list,
                    next_refresh_time: now_s.saturating_add(7 * 86_400),
                    cur_week_finished_count: 0,
                },
            )])
        }

        bf::SET_BATTLE_PASS_VIEWED_REQ => {
            let req = bf::SetBattlePassViewedReq::decode(body).ok()?;
            Some(vec![OutboundPacket::encode(
                bf::SET_BATTLE_PASS_VIEWED_RSP,
                &bf::SetBattlePassViewedRsp {
                    retcode: 0,
                    schedule_id: req.schedule_id,
                },
            )])
        }

        bf::GET_RELIQUARY_DUST_REQ => {
            let req = bf::GetReliquaryDustReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_RELIQUARY_DUST_RSP,
                &bf::GetReliquaryDustRsp {
                    retcode: 0,
                    guid: req.guid,
                },
            )])
        }

        bf::GET_RELIQUARY_DUST_SELECT_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_RELIQUARY_DUST_SELECT_RSP,
            &bf::GetReliquaryDustSelectRsp { retcode: 0 },
        )]),

        bf::GET_DUNGEON_ENTRY_EXPLORE_CONDITION_REQ => {
            let req = bf::GetDungeonEntryExploreConditionReq::decode(body).ok();
            let known = req.is_some_and(|req| {
                let scene = if req.scene_id == 0 { ctx.scene_id } else { req.scene_id };
                cn::maps::dungeon_entry_exists(
                    scene,
                    req.dungeon_entry_scene_point_id,
                    req.dungeon_entry_config_id,
                )
            });
            Some(vec![OutboundPacket::encode(
                bf::GET_DUNGEON_ENTRY_EXPLORE_CONDITION_RSP,
                &bf::GetDungeonEntryExploreConditionRsp {
                    dungeon_entry_cond: known.then(bf::DungeonEntryCond::default),
                    retcode: if known { 0 } else { -1 },
                },
            )])
        }

        bf::GET_BARGAIN_DATA_REQ => {
            let req = bf::GetBargainDataReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_BARGAIN_DATA_RSP,
                &bf::GetBargainDataRsp {
                    retcode: 0,
                    bargain_id: req.bargain_id,
                },
            )])
        }

        bf::TOWER_TEAM_SELECT_REQ => Some(vec![OutboundPacket::encode(
            bf::TOWER_TEAM_SELECT_RSP,
            &bf::TowerTeamSelectRsp { retcode: 0 },
        )]),

        bf::TOWER_ENTER_LEVEL_REQ => {
            let req = bf::TowerEnterLevelReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TOWER_ENTER_LEVEL_RSP,
                &bf::TowerEnterLevelRsp {
                    floor_id: req.enter_point_id,
                    tower_buff_id_list: Vec::new(),
                    retcode: 0,
                    level_index: 1,
                },
            )])
        }

        bf::TRY_ENTER_HOME_REQ => {
            let req = bf::TryEnterHomeReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TRY_ENTER_HOME_RSP,
                &bf::TryEnterHomeRsp {
                    retcode: 0,
                    param_list: Vec::new(),
                    target_uid: req.target_uid,
                },
            )])
        }

        bf::CLIENT_TRANSMIT_REQ => {
            let req = bf::ClientTransmitReq::decode(body).unwrap_or_default();
            if let Some(pos) = req.pos.as_ref() {
                let target_scene = if req.scene_id != 0 { req.scene_id } else { ctx.scene_id };
                state.pending_teleport = Some((target_scene, pos.x, pos.y, pos.z));
            }
            Some(vec![OutboundPacket::encode(
                bf::CLIENT_TRANSMIT_RSP,
                &bf::ClientTransmitRsp {
                    reason: req.reason,
                    retcode: 0,
                },
            )])
        }

        bf::GET_SCENE_AREA_REQ => {
            let req = bf::GetSceneAreaReq::decode(body).unwrap_or_default();
            let scene_id = if req.scene_id != 0 { req.scene_id } else { ctx.scene_id };
            let area_id_list = cn::maps::areas(cn::maps::AreaRequest { scene: scene_id }).areas;
            let city_info_list: Vec<bf::CityInfo> = cn::profile_resources::loaded()
                .and_then(|r| {
                    r.reputation.as_ref().map(|rep| {
                        rep.cities
                            .iter()
                            .map(|c| bf::CityInfo {
                                city_id: c.city_id,
                                level: state.city_levels.get(&c.city_id).copied().unwrap_or(10),
                                crystal_num: 0,
                            })
                            .collect()
                    })
                })
                .unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_SCENE_AREA_RSP,
                &bf::GetSceneAreaRsp {
                    city_info_list,
                    scene_id,
                    area_id_list,
                    retcode: 0,
                },
            )])
        }

        bf::CHANGE_MP_TEAM_AVATAR_REQ => {
            let req = bf::ChangeMpTeamAvatarReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::CHANGE_MP_TEAM_AVATAR_RSP,
                &bf::ChangeMpTeamAvatarRsp {
                    avatar_guid_list: req.avatar_guid_list,
                    cur_avatar_guid: req.cur_avatar_guid,
                    retcode: 0,
                },
            )])
        }

        bf::UNLOCK_TRANS_POINT_REQ => {
            let Ok(req) = bf::UnlockTransPointReq::decode(body) else {
                return Some(Vec::new());
            };
            if req.scene_id != ctx.scene_id || req.point_id == 0 {
                return Some(Vec::new());
            }
            let map = cn::maps::points(
                ctx.uid,
                cn::maps::PointRequest {
                    scene: ctx.scene_id,
                    uid: ctx.uid,
                    relogin: false,
                },
            );
            if map.unlocked_points.binary_search(&req.point_id).is_err() {
                return Some(Vec::new());
            }
            if cn::profile_resources::loaded().is_some_and(|res| {
                res.scene_gadgets
                    .iter()
                    .any(|rows| rows.statue_points(req.scene_id).any(|point| point == req.point_id))
            }) {
                return Some(vec![OutboundPacket::encode(cn::maps::POINT_RSP, &map)]);
            }
            Some(vec![OutboundPacket::encode(
                bf::SCENE_POINT_UNLOCK_NOTIFY,
                &bf::ScenePointUnlockNotify::unlocked(req.scene_id, vec![req.point_id]),
            )])
        }

        bf::ENTER_WORLD_AREA_REQ => {
            let req = bf::EnterWorldAreaReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::ENTER_WORLD_AREA_RSP,
                &bf::EnterWorldAreaRsp {
                    area_id: req.area_id,
                    retcode: 0,
                    area_type: req.area_type,
                },
            )])
        }

        bf::TO_THE_MOON_ENTER_SCENE_REQ => Some(vec![OutboundPacket::encode(
            bf::TO_THE_MOON_ENTER_SCENE_RSP,
            &bf::ToTheMoonEnterSceneRsp { retcode: 0 },
        )]),

        bf::GET_QUEST_LACKING_RESOURCE_REQ => {
            let req = bf::GetQuestLackingResourceReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_QUEST_LACKING_RESOURCE_RSP,
                &bf::GetQuestLackingResourceRsp {
                    retcode: 0,
                    quest_id: req.quest_id,
                },
            )])
        }

        bf::GET_AREA_EXPLORE_POINT_REQ => {
            let req = bf::GetAreaExplorePointReq::decode(body).unwrap_or_default();
            let explore_point_list = vec![1000; req.area_id_list.len()];
            Some(vec![OutboundPacket::encode(
                bf::GET_AREA_EXPLORE_POINT_RSP,
                &bf::GetAreaExplorePointRsp {
                    explore_point_list,
                    retcode: 0,
                    area_id_list: req.area_id_list,
                },
            )])
        }

        bf::REUNION_BRIEF_INFO_REQ => Some(vec![OutboundPacket::encode(
            bf::REUNION_BRIEF_INFO_RSP,
            &bf::ReunionBriefInfoRsp {
                retcode: 0,
                is_activate: false,
            },
        )]),

        ef::GET_COMPOUND_DATA_REQ => {
            let unlock_compound_list = cn::profile_resources::loaded()
                .map(|res| res.compound_ids.clone())
                .unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                ef::GET_COMPOUND_DATA_RSP,
                &ef::GetCompoundDataRsp {
                    unlock_compound_list,
                    retcode: 0,
                    compound_que_data_list: state.compound_queues.clone(),
                },
            )])
        }

        bf::FIX_MATH_REQ => Some(vec![OutboundPacket::encode(
            bf::FIX_MATH_RSP,
            &bf::FixMathRsp { retcode: 0 },
        )]),

        bf::UI_SETTING_INPUT_TYPE_NOTIFY
        | bf::HOME_AVATAR_ALL_FINISH_REWARD_NOTIFY
        | bf::SESSION_FLAG_UPDATE_REQ
        | bf::CHAT_APPLICATION_WARMUP_REQ
        | bf::CLOUDDATA_PICSUPLOADED_REQ
        | bf::CONTROL_EMPTY_REQ
        | bf::SEARCH_MISMATCH_REQ
        | bf::HOME_PING_REQ
        | bf::HOME_CHECK_REQ
        | bf::HOME_ACK_REQ
        | bf::EVT_ENTITY_START_DIE_END_NOTIFY
        | bf::EVT_DESTROY_GADGET_NOTIFY => Some(Vec::new()),

        bf::TRIBAL_REPUTATION_REQ | bf::TRIBAL_REPUTATION_EXPLORE_ID_REQ | bf::REPUTATION_REFRESH_CITY_ID_REQ => {
            Some(Vec::new())
        }

        bf::GET_ALL_UNLOCK_NAME_CARD_REQ => {
            let name_card_list: Vec<u32> = astralia_protocol::resource::catalogs::cached_profile_cosmetics()
                .map(|c| c.namecards.clone())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| vec![runtime_rules().name_card]);
            Some(vec![OutboundPacket::encode(
                bf::GET_ALL_UNLOCK_NAME_CARD_RSP,
                &bf::GetAllUnlockNameCardRsp {
                    name_card_list,
                    retcode: 0,
                },
            )])
        }

        bf::GET_MULTI_AREA_EXPLORE_PERCENT_REQ => {
            let req = bf::GetMultiAreaExplorePercentReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_MULTI_AREA_EXPLORE_PERCENT_RSP,
                &bf::GetMultiAreaExplorePercentRsp {
                    area_id_list: req.area_id_list,
                    area_explore_percent: 1000,
                    retcode: 0,
                },
            )])
        }

        bf::GET_LOCAL_LEGEND_INFO_REQ => {
            let req = bf::GetLocalLegendInfoReq::decode(body).unwrap_or_default();
            let res = cn::profile_resources::loaded();
            let (id_list, monster_info_list) =
                if let Some(legends) = res.as_deref().and_then(|r| r.local_legends.as_ref()) {
                    let requested: BTreeSet<u32> = req.local_legend_id_list.iter().copied().collect();
                    let entries: Vec<_> = legends
                        .legends
                        .iter()
                        .filter(|l| requested.is_empty() || requested.contains(&l.id))
                        .collect();
                    let monsters: Vec<bf::LocalLegendMonsterInfo> = entries
                        .iter()
                        .flat_map(|l| l.models().map(move |model| (l.id, model)))
                        .filter_map(|(id, model)| {
                            let loc = state
                                .legend_locations
                                .get(&model)
                                .or_else(|| legends.locations.get(&model))?;
                            let [x, y, z] = loc.position;
                            Some(bf::LocalLegendMonsterInfo {
                                next_refresh_time: state
                                    .mare_respawn
                                    .get(&model)
                                    .copied()
                                    .filter(|&time| time > ctx.now_ms / 1000)
                                    .unwrap_or_default() as u32,
                                scene_id: loc.scene,
                                pos: Some(bf::Vector { x, y, z }),
                                local_legend_id: id,
                                is_alive: state
                                    .mare_respawn
                                    .get(&model)
                                    .is_none_or(|&time| time <= ctx.now_ms / 1000),
                                legend_monster_id: model,
                                map_layer_id: 0,
                            })
                        })
                        .collect();
                    (entries.iter().map(|l| l.id).collect(), monsters)
                } else {
                    (Vec::new(), Vec::new())
                };
            Some(vec![OutboundPacket::encode(
                bf::GET_LOCAL_LEGEND_INFO_RSP,
                &bf::GetLocalLegendInfoRsp {
                    retcode: 0,
                    local_legend_id_list: id_list,
                    monster_info_list,
                },
            )])
        }

        bf::LOCAL_LEGEND_ID_REQ => {
            let Ok(req) = bf::LocalLegendIdReq::decode(body) else {
                return Some(Vec::new());
            };
            let valid = cn::profile_resources::loaded().is_some_and(|res| {
                res.local_legends
                    .as_ref()
                    .is_some_and(|legends| legends.legends.iter().any(|legend| legend.id == req.local_legend_id))
            });
            if !valid {
                return Some(Vec::new());
            }
            state.extended.seen_local_legends.insert(req.local_legend_id);
            Some(vec![OutboundPacket::encode(
                bf::LEGEND_NOTIFY,
                &bf::LegendNotify {
                    local_legend_id: req.local_legend_id,
                },
            )])
        }

        bf::GET_PUSH_TIPS_REWARD_REQ => {
            let req = bf::GetPushTipsRewardReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_PUSH_TIPS_REWARD_RSP,
                &bf::GetPushTipsRewardRsp {
                    push_tips_id_list: req.push_tips_id_list,
                    retcode: 0,
                },
            )])
        }

        bf::AVATAR_CARD_CHANGE_REQ => Some(vec![OutboundPacket::encode(
            bf::AVATAR_CARD_CHANGE_RSP,
            &bf::AvatarCardChangeRsp { retcode: 0 },
        )]),

        bf::DELETE_FRIEND_REQ => {
            let req = bf::DeleteFriendReq::decode(body).unwrap_or_default();
            state.friend_remarks.remove(&req.target_uid);
            Some(vec![OutboundPacket::encode(
                bf::DELETE_FRIEND_RSP,
                &bf::DeleteFriendRsp {
                    target_uid: req.target_uid,
                    retcode: 0,
                },
            )])
        }

        bf::HUNTING_GIVE_UP_REQ => {
            let req = bf::HuntingGiveUpReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::HUNTING_GIVE_UP_RSP,
                &bf::HuntingGiveUpRsp {
                    hunting_pair: req.hunting_pair,
                    retcode: 0,
                },
            )])
        }

        bf::DUNGEON_ENTRY_INFO_REQ => {
            let req = bf::DungeonEntryInfoReq::decode(body).unwrap_or_default();
            let scene_id = if req.scene_id != 0 { req.scene_id } else { ctx.scene_id };
            let mut entries = Vec::new();
            let mut recommend = 0u32;
            if let Some(res) = cn::profile_resources::loaded()
                && let Some(wm) = &res.world_map
                && let Some(found) = wm
                    .dungeons
                    .iter()
                    .find(|d| d.scene_id == scene_id && d.point_id == req.point_id)
            {
                for &did in &found.dungeon_ids {
                    if recommend == 0 {
                        recommend = did;
                    }
                    entries.push(bf::DungeonEntryInfo {
                        cur_progress: 0,
                        next_refresh_time: 0,
                        dungeon_id: did,
                        is_passed: true,
                        max_boss_chest_num: 1,
                    });
                }
            }
            let point_info = (!entries.is_empty())
                .then(|| {
                    vec![bf::DungeonEntryPointInfo {
                        first_pass_reward_status: 0,
                        recommend_dungeon_id: recommend,
                        dungeon_entry_list: entries.clone(),
                        scene_id,
                        point_id: req.point_id,
                    }]
                })
                .unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::DUNGEON_ENTRY_INFO_RSP,
                &bf::DungeonEntryInfoRsp {
                    dungeon_entry_point_list: point_info,
                    point_id: req.point_id,
                    retcode: 0,
                    dungeon_entry_list: entries,
                    dungeon_flag: req.dungeon_flag,
                    first_pass_reward_status: 0,
                    recommend_dungeon_id: recommend,
                },
            )])
        }

        bf::DUNGEON_QUICK_OPEN_REQ => {
            let req = bf::DungeonQuickOpenReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::DUNGEON_QUICK_OPEN_RSP,
                &bf::DungeonQuickOpenRsp {
                    dungeon_entry_config_id: req.dungeon_entry_config_id,
                    retcode: 0,
                },
            )])
        }

        bf::DUNGEON_LOWER_DIFFICULTY_REQ => {
            let req = bf::DungeonLowerDifficultyReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::DUNGEON_LOWER_DIFFICULTY_RSP,
                &bf::DungeonLowerDifficultyRsp {
                    dungeon_id: req.dungeon_id,
                    lower_difficulty_id: req.lower_difficulty_id,
                    retcode: 0,
                },
            )])
        }

        bf::DUNGEON_DIE_OPTION_REQ => {
            let req = bf::DungeonDieOptionReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::DUNGEON_DIE_OPTION_RSP,
                &bf::DungeonDieOptionRsp {
                    die_option: req.die_option,
                    revive_count: 0,
                    retcode: 0,
                },
            )])
        }

        bf::DUNGEON_PLAYER_DIE_REQ => Some(vec![OutboundPacket::encode(
            bf::DUNGEON_PLAYER_DIE_RSP,
            &bf::DungeonPlayerDieRsp { retcode: 0 },
        )]),

        bf::DUNGEON_INTERRUPT_CHALLENGE_REQ => {
            let req = bf::DungeonInterruptChallengeReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::DUNGEON_INTERRUPT_CHALLENGE_RSP,
                &bf::DungeonInterruptChallengeRsp {
                    retcode: 0,
                    challenge_index: req.challenge_index,
                    group_id: req.group_id,
                    challenge_id: req.challenge_id,
                },
            )])
        }

        bf::GET_DUNGEON_ENTRY_FIRST_PASS_REWARD_STATUS_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_DUNGEON_ENTRY_FIRST_PASS_REWARD_STATUS_RSP,
            &bf::GetDungeonEntryFirstPassRewardStatusRsp {
                dungeon_config_id_list: Vec::new(),
                retcode: 0,
                dungeon_entry_id_list: Vec::new(),
            },
        )]),

        bf::GET_FOCUS_MODE_CONFLICT_PARENT_QUEST_REQ => {
            let req = bf::GetFocusModeConflictParentQuestReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_FOCUS_MODE_CONFLICT_PARENT_QUEST_RSP,
                &bf::GetFocusModeConflictParentQuestRsp {
                    conflict_quest_flag: false,
                    retcode: 0,
                    conflict_config_id_list: Vec::new(),
                    parent_quest_id: req.parent_quest_id,
                    quest_id_list: Vec::new(),
                },
            )])
        }

        bf::GET_RELIQUARY_LOCK_GENERAL_OPTION_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_RELIQUARY_LOCK_GENERAL_OPTION_RSP,
            &bf::GetReliquaryLockGeneralOptionRsp {
                reliquary_entry_id_list: Vec::new(),
                retcode: 0,
                reliquary_config_id_list: Vec::new(),
            },
        )]),

        bf::GET_RELIQUARY_OFFERING_REQ => {
            let req = bf::GetReliquaryOfferingReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_RELIQUARY_OFFERING_RSP,
                &bf::GetReliquaryOfferingRsp {
                    item_list: req.item_list,
                    reliquary_guid_list: req.reliquary_guid_list,
                    schedule_id: req.schedule_id,
                    retcode: 0,
                },
            )])
        }

        bf::GET_RELIQUARY_TRANSFER_REQ => {
            let req = bf::GetReliquaryTransferReq::decode(body).unwrap_or_default();
            let mut deleted_guids = Vec::new();
            let mut total_exp: u32 = 0;
            for &guid in &req.guid_list {
                let Some(item) = ctx.inventory.get(&guid) else {
                    continue;
                };
                if state.is_equip_locked(guid) {
                    continue;
                }
                let relic_exp = item
                    .equipment
                    .as_ref()
                    .and_then(|e| e.reliquary.as_ref())
                    .map(|r| {
                        let base = 3780u32;
                        let lv_bonus = r.level.saturating_sub(1).saturating_mul(1500);
                        base.saturating_add(lv_bonus).saturating_add(r.exp)
                    })
                    .unwrap_or(2500);
                total_exp = total_exp.saturating_add(relic_exp);
                state.deleted_item_guids.insert(guid);
                deleted_guids.push(guid);
            }
            let loaded = cn::profile_resources::loaded();
            let salvage_defs: Vec<(u32, u32)> = loaded
                .as_deref()
                .and_then(|r| r.extended_gameplay.as_ref())
                .filter(|eg| !eg.salvage_materials.is_empty())
                .map(|eg| eg.salvage_materials.iter().map(|m| (m.item_id, m.exp.max(1))).collect())
                .unwrap_or_else(|| runtime_rules().salvage.clone());
            let mut transfer_item_list = Vec::new();
            let mut granted_store_items = Vec::new();
            let mut rem_exp = total_exp;
            for (idx, &(item_id, unit_exp)) in salvage_defs.iter().enumerate() {
                let is_last = idx + 1 == salvage_defs.len();
                let count = if is_last && rem_exp > 0 {
                    rem_exp.div_ceil(unit_exp)
                } else {
                    rem_exp / unit_exp
                };
                rem_exp = rem_exp.saturating_sub(count.saturating_mul(unit_exp));
                if count > 0 {
                    transfer_item_list.push(bf::ItemParam { item_id, count });
                    if let Some(existing) = ctx.inventory.values().find(|i| i.item_id == item_id) {
                        let mut updated = existing.clone();
                        let new_cnt = updated
                            .material
                            .as_ref()
                            .map(|m| m.count)
                            .unwrap_or(0)
                            .saturating_add(count);
                        if let Some(m) = updated.material.as_mut() {
                            m.count = new_cnt;
                        }
                        state.item_count_overrides.insert(item_id, new_cnt);
                        granted_store_items.push(updated);
                    } else {
                        let guid = state.next_crafted_guid;
                        state.next_crafted_guid = state.next_crafted_guid.saturating_add(1);
                        state.item_count_overrides.insert(item_id, count);
                        granted_store_items.push(cn::StoreItem {
                            item_id,
                            guid,
                            material: Some(cn::MaterialItem { count }),
                            equipment: None,
                            beyond_material: None,
                            facility: None,
                            furniture: None,
                            tps_weapon: None,
                        });
                    }
                }
            }
            let mut out = Vec::new();
            if !deleted_guids.is_empty() {
                out.push(OutboundPacket::encode(
                    cn::STORE_DELETE_NOTIFY,
                    &cn::StoreDelete {
                        store: 1,
                        guids: deleted_guids,
                    },
                ));
            }
            if !granted_store_items.is_empty() {
                out.push(OutboundPacket::encode(
                    cn::STORE_CHANGE_NOTIFY,
                    &cn::StoreChange {
                        store: 1,
                        items: granted_store_items,
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::GET_RELIQUARY_TRANSFER_RSP,
                &bf::GetReliquaryTransferRsp {
                    reliquary_entry_id: 0,
                    reliquary_group_id: 0,
                    retcode: 0,
                    reliquary_config_id: 0,
                    transfer_item_list,
                },
            ));
            Some(out)
        }

        bf::HOME_CHANGE_MODULE_REQ => {
            let req = bf::HomeChangeModuleReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::HOME_CHANGE_MODULE_RSP,
                &bf::HomeChangeModuleRsp {
                    target_module_id: req.target_module_id,
                    retcode: 0,
                },
            )])
        }

        bf::HOME_CHOOSE_MODULE_REQ => {
            let req = bf::HomeChooseModuleReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::HOME_CHOOSE_MODULE_RSP,
                &bf::HomeChooseModuleRsp {
                    retcode: 0,
                    module_id: req.module_id,
                },
            )])
        }

        bf::HOME_CHANGE_EDIT_MODE_REQ => {
            let Ok(req) = bf::HomeChangeEditModeReq::decode(body) else {
                return None;
            };
            let mut basic = cn::maps::home_basic(ctx.scene_id, ctx.uid);
            let accepted = basic.is_some();
            let mut packets = Vec::new();
            if let Some(basic) = &mut basic {
                packets.push(OutboundPacket::encode(
                    bf::HOME_PRE_CHANGE_EDIT_MODE_NOTIFY,
                    &bf::HomePreChangeEditModeNotify {
                        is_enter_edit_mode: req.is_enter_edit_mode,
                    },
                ));
                if let Some(info) = &mut basic.info {
                    info.in_edit_mode = req.is_enter_edit_mode;
                }
                packets.push(OutboundPacket::encode(cn::maps::HOME_BASIC_NOTIFY, basic));
            }
            packets.push(OutboundPacket::encode(
                bf::HOME_CHANGE_EDIT_MODE_RSP,
                &bf::HomeChangeEditModeRsp {
                    retcode: i32::from(!accepted),
                    is_enter_edit_mode: accepted && req.is_enter_edit_mode,
                },
            ));
            Some(packets)
        }

        bf::GET_HOME_LEVEL_UP_REWARD_REQ => {
            let req = bf::GetHomeLevelUpRewardReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_HOME_LEVEL_UP_REWARD_RSP,
                &bf::GetHomeLevelUpRewardRsp {
                    retcode: 0,
                    level: req.level,
                },
            )])
        }

        bf::GET_HOME_EXCHANGE_WOOD_INFO_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_HOME_EXCHANGE_WOOD_INFO_RSP,
            &bf::GetHomeExchangeWoodInfoRsp { retcode: 0 },
        )]),

        bf::HOME_AVATAR_REWARD_EVENT_GET_REQ => {
            let req = bf::HomeAvatarRewardEventGetReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::HOME_AVATAR_REWARD_EVENT_GET_RSP,
                &bf::HomeAvatarRewardEventGetRsp {
                    event_id: req.event_id,
                    item_list: Vec::new(),
                    retcode: 0,
                },
            )])
        }

        bf::FURNITURE_MAKE_SLOT_UNLOCK_REQ => {
            let req = bf::FurnitureMakeSlotUnlockReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::FURNITURE_MAKE_SLOT_UNLOCK_RSP,
                &bf::FurnitureMakeSlotUnlockRsp {
                    retcode: 0,
                    furniture_make_slot_num: req.furniture_make_slot_num,
                },
            )])
        }

        bf::BACK_MY_WORLD_REQ => Some(vec![OutboundPacket::encode(
            bf::BACK_MY_WORLD_RSP,
            &bf::BackMyWorldRsp { retcode: 0 },
        )]),

        bf::PLAYER_APPLY_ENTER_MP_REQ => {
            let req = bf::PlayerApplyEnterMpReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::PLAYER_APPLY_ENTER_MP_RSP,
                &bf::PlayerApplyEnterMpRsp {
                    target_uid: req.target_uid,
                    param: 0,
                    retcode: 0,
                },
            )])
        }

        bf::SCENE_KICK_PLAYER_REQ => {
            let req = bf::SceneKickPlayerReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::SCENE_KICK_PLAYER_RSP,
                &bf::SceneKickPlayerRsp {
                    retcode: 0,
                    target_uid: req.target_uid,
                },
            )])
        }

        bf::MP_PLAY_OWNER_CHECK_REQ => {
            let req = bf::MpPlayOwnerCheckReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::MP_PLAY_OWNER_CHECK_RSP,
                &bf::MpPlayOwnerCheckRsp {
                    is_skip_match: req.is_skip_match,
                    wrong_uid: 0,
                    mp_play_id: req.mp_play_id,
                    retcode: 0,
                },
            )])
        }

        bf::MP_PLAY_OWNER_START_INVITE_REQ => {
            let req = bf::MpPlayOwnerStartInviteReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::MP_PLAY_OWNER_START_INVITE_RSP,
                &bf::MpPlayOwnerStartInviteRsp {
                    retcode: 0,
                    is_skip_match: req.is_skip_match,
                    mp_play_id: req.mp_play_id,
                },
            )])
        }

        bf::MP_PLAY_GUEST_REPLY_INVITE_REQ => {
            let req = bf::MpPlayGuestReplyInviteReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::MP_PLAY_GUEST_REPLY_INVITE_RSP,
                &bf::MpPlayGuestReplyInviteRsp {
                    retcode: 0,
                    mp_play_id: req.mp_play_id,
                },
            )])
        }

        bf::SCENE_PLAY_GUEST_REPLY_INVITE_REQ => {
            let req = bf::ScenePlayGuestReplyInviteReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::SCENE_PLAY_GUEST_REPLY_INVITE_RSP,
                &bf::ScenePlayGuestReplyInviteRsp {
                    play_id: req.play_id,
                    is_agree: req.is_agree,
                    retcode: 0,
                },
            )])
        }

        bf::ENTER_FISHING_REQ => {
            let req = bf::EnterFishingReq::decode(body).unwrap_or_default();
            state.active_fishing_pool_id = req.fish_pool_id;
            Some(vec![
                OutboundPacket::encode(
                    bf::FISH_POOL_DATA_NOTIFY,
                    &bf::FishPoolDataNotify {
                        entity_id: req.fish_pool_id,
                        today_fish_num: 0,
                    },
                ),
                OutboundPacket::encode(
                    bf::ENTER_FISHING_RSP,
                    &bf::EnterFishingRsp {
                        fish_pool_id: req.fish_pool_id,
                        retcode: 0,
                    },
                ),
            ])
        }

        bf::START_FISHING_REQ => {
            let req = bf::StartFishingReq::decode(body).unwrap_or_default();
            if req.fish_pool_id != 0 {
                state.active_fishing_pool_id = req.fish_pool_id;
            }
            Some(vec![OutboundPacket::encode(
                bf::START_FISHING_RSP,
                &bf::StartFishingRsp {
                    fish_pool_id: req.fish_pool_id,
                    retcode: 0,
                },
            )])
        }

        bf::TOWER_BUFF_SELECT_REQ => {
            let req = bf::TowerBuffSelectReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TOWER_BUFF_SELECT_RSP,
                &bf::TowerBuffSelectRsp {
                    tower_buff_id: req.tower_buff_id,
                    retcode: 0,
                },
            )])
        }

        bf::TOWER_GET_FLOOR_STAR_REWARD_REQ => {
            let req = bf::TowerGetFloorStarRewardReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TOWER_GET_FLOOR_STAR_REWARD_RSP,
                &bf::TowerGetFloorStarRewardRsp {
                    floor_id: req.floor_id,
                    retcode: 0,
                },
            )])
        }

        bf::TOWER_RECORD_HANDBOOK_REQ if body.is_empty() => Some(vec![OutboundPacket::encode(
            bf::TOWER_RECORD_HANDBOOK_RSP,
            &bf::TowerRecordHandbookRsp { retcode: 0 },
        )]),
        bf::TAKE_TOWER_SKIP_REWARD_REQ => {
            state.extended.tower_skip_reward_taken = true;
            let mut out = Vec::new();
            let now_s = (ctx.now_ms / 1000) as u32;
            if let Some(ext) = cn::profile_resources::loaded().and_then(|r| r.extended_gameplay.as_ref().cloned())
                && ext.latest_tower_schedule != 0
            {
                let tower_floor_record_list = ext
                    .tower_floors
                    .iter()
                    .copied()
                    .map(|floor_id| ef::TowerFloorRecord {
                        floor_star_reward_progress: 9,
                        floor_id,
                        passed_level_map: [(1, 3), (2, 3), (3, 3)].into_iter().collect(),
                    })
                    .collect();
                out.push(OutboundPacket::encode(
                    ef::TOWER_ALL_DATA_RSP,
                    &ef::TowerAllDataRsp {
                        tower_type_id: 1,
                        retcode: 0,
                        is_first_interact: false,
                        tower_floor_record_list,
                        tower_schedule_id: ext.latest_tower_schedule,
                        is_finished_entrance_floor: true,
                        tower_config_id: 1,
                        next_schedule_change_time: now_s.saturating_add(30 * 86_400),
                        tower_group_id: 1,
                        tower_id: 1,
                        tower_entry_id: 1,
                        schedule_start_time: now_s.saturating_sub(86_400),
                        tower_skip_floor_state: 2,
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::TAKE_TOWER_SKIP_REWARD_RSP,
                &bf::TakeTowerSkipRewardRsp {
                    is_reward_taken: true,
                    retcode: 0,
                },
            ));
            Some(out)
        }

        bf::ROLE_COMBAT_SET_RENT_AVATAR_REQ => {
            let req = bf::RoleCombatSetRentAvatarReq::decode(body).unwrap_or_default();
            state.role_combat_rent_avatars = req.combat_id_list.clone();
            Some(vec![OutboundPacket::encode(
                bf::ROLE_COMBAT_SET_RENT_AVATAR_RSP,
                &bf::RoleCombatSetRentAvatarRsp {
                    retcode: 0,
                    combat_id_list: req.combat_id_list,
                },
            )])
        }

        ef::GCGDS_CHANGE_CARD_BACK_REQ => {
            let req = ef::GcgdsChangeCardBackReq::decode(body).ok()?;
            let profile = cn::profile_resources::loaded();
            let valid = profile.as_ref().and_then(|r| r.gcg_decks.as_ref()).is_some_and(|r| {
                set_gcg_deck_design(state, r, req.deck_id, req.deck_flag, req.card_back_id, true)
            });
            Some(vec![OutboundPacket::encode(
                ef::GCGDS_CHANGE_CARD_BACK_RSP,
                &ef::GcgdsChangeCardBackRsp {
                    deck_flag: req.deck_flag,
                    deck_id: req.deck_id,
                    gcg_deck_back_id: req.card_back_id,
                    retcode: if valid { 0 } else { -1 },
                },
            )])
        }
        ef::GCGDS_CHANGE_FIELD_REQ => {
            let req = ef::GcgdsChangeFieldReq::decode(body).ok()?;
            let profile = cn::profile_resources::loaded();
            let valid = profile
                .as_ref()
                .and_then(|r| r.gcg_decks.as_ref())
                .is_some_and(|r| set_gcg_deck_design(state, r, req.deck_id, req.deck_flag, req.field_id, false));
            Some(vec![OutboundPacket::encode(
                ef::GCGDS_CHANGE_FIELD_RSP,
                &ef::GcgdsChangeFieldRsp {
                    deck_flag: req.deck_flag,
                    deck_id: req.deck_id,
                    gcg_deck_field_id: req.field_id,
                    retcode: if valid { 0 } else { -1 },
                },
            )])
        }
        bf::GCGDS_CHANGE_CARD_FACE_REQ => {
            let req = bf::GcgdsChangeCardFaceReq::decode(body).unwrap_or_default();
            let valid = cn::profile_resources::loaded().is_some_and(|resources| {
                resources.gcg_decks.as_ref().is_some_and(|cards| {
                    cards.collectible_ids.contains(&req.card_id)
                        && (req.face_type == 0
                            || cards
                                .card_faces
                                .get(&req.card_id)
                                .is_some_and(|faces| faces.contains(&req.face_type)))
                })
            });
            if valid {
                if req.face_type == 0 {
                    state.gcg_card_faces.remove(&req.card_id);
                } else {
                    state.gcg_card_faces.insert(req.card_id, req.face_type);
                }
            }
            Some(vec![OutboundPacket::encode(
                bf::GCGDS_CHANGE_CARD_FACE_RSP,
                &bf::GcgdsChangeCardFaceRsp {
                    retcode: if valid { 0 } else { -1 },
                    face_type: req.face_type,
                    card_id: req.card_id,
                },
            )])
        }

        bf::GCG_DECK_REQ => {
            let req = bf::GcgDeckReq::decode(body).ok();
            let res = cn::profile_resources::loaded();
            let mut out = Vec::new();
            let ids = if let (Some(req), Some(cards)) = (req, res.as_ref().and_then(|r| r.gcg_decks.as_ref())) {
                let snapshot = gcg_deck_snapshot(state, cards);
                let ids = snapshot
                    .deck_list
                    .iter()
                    .filter(|deck| req.gcg_deck_id_list.is_empty() || req.gcg_deck_id_list.contains(&deck.id))
                    .map(|deck| deck.id)
                    .collect();
                out.push(OutboundPacket::encode(bf::GCG_DS_DATA_NOTIFY, &snapshot));
                Some(ids)
            } else {
                None
            };
            out.push(OutboundPacket::encode(
                bf::GCG_DECK_REFRESH_RSP,
                &bf::GcgDeckRefreshRsp {
                    retcode: if ids.is_some() { 0 } else { -1 },
                    gcg_deck_id_list: ids.unwrap_or_default(),
                },
            ));
            Some(out)
        }

        ef::GCGDS_DECK_SAVE_REQ => {
            let req = ef::GCGDSDeckSaveReq::decode(body).ok();
            let mut out = Vec::new();
            let mut rsp = ef::GCGDSDeckSaveRsp {
                retcode: -1,
                ..Default::default()
            };
            if let Some(req) = req {
                rsp.deck_id = req.deck_id;
                let resources = cn::profile_resources::loaded();
                if let Some(cards) = resources.as_ref().and_then(|res| res.gcg_decks.as_ref())
                    && cards.slot_ids.contains(&req.deck_id)
                    && let Some(name) = sanitize_text(&req.name, 64)
                {
                    rsp.is_valid = gcg_deck_valid(cards, &req.character_card_list, &req.card_list);
                    if rsp.is_valid {
                        rsp.retcode = 0;
                        rsp.create_time = state
                            .gcg_decks
                            .get(&req.deck_id)
                            .map_or((ctx.now_ms / 1000) as u32, |deck| deck.create_time);
                        state.gcg_decks.insert(
                            req.deck_id,
                            bf::GCGDSDeckData {
                                id: req.deck_id,
                                is_valid: true,
                                create_time: rsp.create_time,
                                name: name.clone(),
                                character_card_list: req.character_card_list,
                                card_list: req.card_list,
                                ..state.gcg_decks.get(&req.deck_id).cloned().unwrap_or_default()
                            },
                        );
                        state.gcg_deck_names.insert(req.deck_id, name);
                        out.push(OutboundPacket::encode(
                            bf::GCG_DS_DECK_UPDATE_NOTIFY,
                            &bf::GCGDSDeckUpdateNotify {
                                deck_id: req.deck_id,
                                is_valid: true,
                            },
                        ));
                    }
                }
            }
            out.push(OutboundPacket::encode(ef::GCGDS_DECK_SAVE_RSP, &rsp));
            Some(out)
        }

        ef::SAVE_RELIQUARY_WEAR_CUSTOM_DATA_REQ => {
            if let Ok(req) = ef::SaveReliquaryWearCustomDataReq::decode(body)
                && let Some(filter) = req.custom_data
                && filter.main_prop_type_list.len() <= 32
                && filter.main_prop_type_map.len() <= 32
                && filter.append_prop_type_list.len() <= 32
                && filter.reliquary_set_id_list.len() <= 64
            {
                let key = (filter.avatar_id, filter.avatar_element_type, filter.index);
                if state.reliquary_filters.contains_key(&key) || state.reliquary_filters.len() < 128 {
                    state.reliquary_filters.insert(key, filter);
                }
            }
            Some(Vec::new())
        }

        ef::DELETE_RELIQUARY_WEAR_CUSTOM_DATA_REQ => {
            let req = ef::DeleteReliquaryWearCustomDataReq::decode(body).unwrap_or_default();
            state
                .reliquary_filters
                .remove(&(req.avatar_id, req.avatar_element_type, req.index));
            Some(vec![OutboundPacket::encode(
                ef::DELETE_RELIQUARY_WEAR_CUSTOM_DATA_RSP,
                &ef::DeleteReliquaryWearCustomDataRsp {
                    avatar_element_type: req.avatar_element_type,
                    retcode: 0,
                    index: req.index,
                    avatar_id: req.avatar_id,
                },
            )])
        }

        ef::DELETE_RELIQUARY_WEAR_CUSTOM_DATA_ALT_REQ => {
            let req = ef::DeleteReliquaryWearCustomDataAltReq::decode(body).unwrap_or_default();
            state
                .reliquary_filters
                .remove(&(req.avatar_id, req.avatar_element_type, req.index));
            Some(vec![OutboundPacket::encode(
                ef::DELETE_RELIQUARY_WEAR_CUSTOM_DATA_RSP,
                &ef::DeleteReliquaryWearCustomDataRsp {
                    avatar_element_type: req.avatar_element_type,
                    retcode: 0,
                    index: req.index,
                    avatar_id: req.avatar_id,
                },
            )])
        }

        ef::RELIC_SIDE_FILTER_REQ => {
            let Ok(req) = ef::RelicSideFilterReq::decode(body) else {
                return Some(Vec::new());
            };
            if req.uint32_pair_list.len() > 128 {
                return Some(Vec::new());
            }
            state.relic_side_filters = req.uint32_pair_list;
            Some(vec![reliquary_filter_state_packet(state)])
        }

        ef::RELIC_QUICK_EQUIP_REQ => {
            let req = ef::RelicQuickEquipReq::decode(body).unwrap_or_default();
            let param_list = req.relic_info.into_iter().collect();
            Some(vec![OutboundPacket::encode(
                ef::RELIC_FILTER_RSP,
                &ef::RelicFilterRsp { param_list, retcode: 0 },
            )])
        }

        ef::GET_RELIQUARY_WEAR_CUSTOM_DATA_REQ => {
            let req = ef::GetReliquaryWearCustomDataReq::decode(body).ok();
            Some(vec![OutboundPacket::encode(
                ef::GET_RELIQUARY_WEAR_CUSTOM_DATA_RSP,
                &ef::GetReliquaryWearCustomDataRsp {
                    retcode: if req.is_some() { 0 } else { -1 },
                    custom_data_list: req
                        .map(|req| {
                            state
                                .reliquary_filters
                                .values()
                                .filter(|filter| {
                                    filter.is_all
                                        || (filter.avatar_id == req.avatar_id
                                            && filter.avatar_element_type == req.avatar_element_type)
                                })
                                .cloned()
                                .collect()
                        })
                        .unwrap_or_default(),
                },
            )])
        }

        ef::MUSIC_GAME_BOOK_SAVE_SETTINGS_REQ => {
            let settings = ef::MusicGameBookSaveSettingsReq::decode(body)
                .ok()
                .and_then(|req| req.setting);
            if let Some(settings) = settings.as_ref() {
                state.music_game_settings = Some(settings.clone());
            }
            Some(vec![OutboundPacket::encode(
                ef::MUSIC_GAME_BOOK_SAVE_SETTINGS_RSP,
                &ef::MusicGameBookSaveSettingsRsp {
                    retcode: if settings.is_some() { 0 } else { -1 },
                    setting: settings,
                },
            )])
        }

        bf::GCGDS_CHANGE_DECK_NAME_REQ => {
            let req = bf::GcgdsChangeDeckNameReq::decode(body).unwrap_or_default();
            let name = sanitize_text(&req.name, 64).filter(|name| !name.is_empty());
            let known = cn::profile_resources::loaded().is_none_or(|res| {
                res.gcg_decks
                    .as_ref()
                    .is_some_and(|cards| cards.slot_ids.contains(&req.deck_id))
            });
            if known
                && !req.is_only_check
                && let Some(name) = &name
            {
                state.gcg_deck_names.insert(req.deck_id, name.clone());
            }
            Some(vec![OutboundPacket::encode(
                bf::GCGDS_CHANGE_DECK_NAME_RSP,
                &bf::GcgdsChangeDeckNameRsp {
                    retcode: if known && name.is_some() { 0 } else { -1 },
                    name: name.unwrap_or_default(),
                    is_only_check: req.is_only_check,
                    deck_id: req.deck_id,
                },
            )])
        }

        bf::GCG_GROWTH_LEVEL_TAKE_REWARD_REQ => {
            let req = bf::GcgGrowthLevelTakeRewardReq::decode(body).unwrap_or_default();
            let recorded = cn::profile_resources::loaded()
                .and_then(|resources| {
                    resources
                        .gcg_decks
                        .as_ref()
                        .map(|cards| cards.levels_with_rewards.contains(&req.level))
                })
                .unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GCG_GROWTH_LEVEL_TAKE_REWARD_RSP,
                &bf::GcgGrowthLevelTakeRewardRsp {
                    level: req.level,
                    retcode: if recorded { 0 } else { -1 },
                },
            )])
        }

        bf::GCG_REPLAY_SET_FAVORITE_REQ => {
            let req = bf::GcgReplaySetFavoriteReq::decode(body).unwrap_or_default();
            if req.is_favorite {
                state.gcg_favorite_replays.insert(req.id);
            } else {
                state.gcg_favorite_replays.remove(&req.id);
            }
            Some(vec![OutboundPacket::encode(
                bf::GCG_REPLAY_SET_FAVORITE_RSP,
                &bf::GcgReplaySetFavoriteRsp {
                    is_favorite: req.is_favorite,
                    id: req.id,
                    retcode: 0,
                },
            )])
        }

        bf::GCG_INVITE_GUEST_BATTLE_REQ => {
            let req = bf::GcgInviteGuestBattleReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GCG_INVITE_GUEST_BATTLE_RSP,
                &bf::GcgInviteGuestBattleRsp {
                    confirm_end_time: 0,
                    festival_mode_type: req.festival_mode_type,
                    uid: req.uid,
                    retcode: 0,
                    punish_end_time: 0,
                },
            )])
        }

        ef::GCG_INVITE_LEVEL_TYPE_REQ | ef::GCG_CLEAR_REQ => {
            let profile = cn::profile_resources::loaded();
            let cards = profile.as_ref().and_then(|profile| profile.gcg_decks.as_ref());
            Some(handle_gcg_challenge(
                state,
                ctx.uid,
                cmd_id,
                body.as_ref(),
                cards,
                cards.is_some_and(|cards| cards.duel_location.is_some()),
            ))
        }

        ef::GCG_ASK_DUEL_REQ => Some(
            state
                .gcg_duel
                .as_ref()
                .map(|duel| vec![duel.ask_duel_rsp()])
                .unwrap_or_default(),
        ),

        ef::GCG_GAME_BRIEF_SYNC_LOAD_ACK_REQ | ef::GCG_GAME_SYNC_LOAD_ACK_REQ => {
            if let Some(duel) = state.gcg_duel.as_ref().filter(|duel| duel.is_loading()) {
                Some(vec![duel.ask_duel_rsp()])
            } else {
                Some(Vec::new())
            }
        }

        ef::GCG_INIT_FINISH_REQ => {
            if let Some(duel) = state.gcg_duel.as_mut() {
                Some(duel.init_finish_packets())
            } else {
                Some(vec![OutboundPacket::encode(
                    ef::GCG_INIT_FINISH_RSP,
                    &ef::GcgInitFinishRsp { retcode: 0 },
                )])
            }
        }

        ef::GCG_SKILL_PREVIEW_ASK_REQ => Some(vec![OutboundPacket::encode(
            ef::GCG_SKILL_PREVIEW_ASK_RSP,
            &ef::GCGSkillPreviewAskRsp {
                retcode: if state.gcg_duel.is_some() { 0 } else { -1 },
            },
        )]),

        ef::GCG_OPERATION_REQ => {
            let req = ef::GCGOperationReq::decode(body).unwrap_or_default();
            if let Some(duel) = state.gcg_duel.as_mut() {
                Some(duel.handle_operation(&req))
            } else {
                Some(vec![OutboundPacket::encode(
                    ef::GCG_OPERATION_RSP,
                    &ef::GCGOperationRsp {
                        gcg_id: req.gcg_id,
                        retcode: 0,
                    },
                )])
            }
        }

        ef::GCG_SETTLE_OPTION_REQ => Some(vec![OutboundPacket::encode(
            ef::GCG_SETTLE_OPTION_RSP,
            &ef::GCGSettleOptionRsp {
                retcode: if state.has_settled_gcg_duel() { 0 } else { -1 },
            },
        )]),

        bf::SET_CODEX_PUSHTIPS_READ_REQ => {
            let req = bf::SetCodexPushtipsReadReq::decode(body).unwrap_or_default();
            if let Some(tip_id) = cn::profile_resources::loaded()
                .and_then(|profile| profile.codex.as_ref()?.codex_push_tip_ids.get(&req.codex_id).copied())
            {
                state.read_push_tips.insert(tip_id);
            }
            Some(vec![OutboundPacket::encode(
                bf::SET_CODEX_PUSHTIPS_READ_RSP,
                &bf::SetCodexPushtipsReadRsp {
                    type_id: req.type_id,
                    codex_id: req.codex_id,
                    retcode: 0,
                },
            )])
        }

        bf::SET_RELIQUARY_STAR_STATE_REQ => {
            let req = bf::SetReliquaryStarStateReq::decode(body).unwrap_or_default();
            let Some(mut item) = ctx
                .inventory
                .get(&req.target_reliquary_guid)
                .cloned()
                .filter(|item| item.equipment.as_ref().is_some_and(|equip| equip.reliquary.is_some()))
            else {
                return Some(vec![OutboundPacket::encode(
                    bf::SET_RELIQUARY_STAR_STATE_RSP,
                    &bf::SetReliquaryStarStateRsp {
                        retcode: -1,
                        target_reliquary_guid: req.target_reliquary_guid,
                        is_relic_starred: false,
                    },
                )]);
            };
            if req.is_relic_starred {
                state.starred_reliquaries.insert(req.target_reliquary_guid);
                state.equip_locks.insert(req.target_reliquary_guid);
            } else {
                state.starred_reliquaries.remove(&req.target_reliquary_guid);
            }
            let mut out = Vec::new();
            if let Some(equip) = &mut item.equipment {
                equip.is_locked = state.is_equip_locked(req.target_reliquary_guid);
                if let Some(reliquary) = &mut equip.reliquary {
                    reliquary.is_relic_starred = req.is_relic_starred;
                }
                out.push(OutboundPacket::encode(
                    cn::STORE_CHANGE_NOTIFY,
                    &cn::StoreChange {
                        store: 1,
                        items: vec![item],
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::SET_RELIQUARY_STAR_STATE_RSP,
                &bf::SetReliquaryStarStateRsp {
                    retcode: 0,
                    target_reliquary_guid: req.target_reliquary_guid,
                    is_relic_starred: req.is_relic_starred,
                },
            ));
            Some(out)
        }

        bf::RELIQUARY_PROMOTE_REQ => {
            let req = bf::ReliquaryPromoteReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::RELIQUARY_PROMOTE_RSP,
                &bf::ReliquaryPromoteRsp {
                    reliquary_id_list: Vec::new(),
                    reliquary_config_id_list: Vec::new(),
                    retcode: 0,
                    target_reliquary_guid: req.target_guid,
                    reliquary_id: 0,
                    promote_id: 0,
                },
            )])
        }

        bf::GET_RELIQUARY_PURCHASE_REQ => {
            let req = bf::GetReliquaryPurchaseReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::GET_RELIQUARY_PURCHASE_RSP,
                &bf::GetReliquaryPurchaseRsp {
                    config_id: req.config_id,
                    retcode: 0,
                    schedule_id: req.schedule_id,
                },
            )])
        }

        bf::FOCUS_AVATAR_REQ => {
            let req = bf::FocusAvatarReq::decode(body).unwrap_or_default();
            if req.is_focus {
                state.focused_avatars.insert(req.avatar_guid);
            } else {
                state.focused_avatars.remove(&req.avatar_guid);
            }
            Some(vec![OutboundPacket::encode(
                bf::FOCUS_AVATAR_RSP,
                &bf::FocusAvatarRsp {
                    avatar_guid: req.avatar_guid,
                    is_focus: req.is_focus,
                    retcode: 0,
                },
            )])
        }

        bf::FINISH_MAIN_COOP_REQ => {
            let req = bf::FinishMainCoopReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::FINISH_MAIN_COOP_RSP,
                &bf::FinishMainCoopRsp {
                    id: req.id,
                    retcode: 0,
                    ending_save_point_id: req.ending_save_point_id,
                },
            )])
        }

        bf::TAKE_COOP_REWARD_REQ => {
            let req = bf::TakeCoopRewardReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TAKE_COOP_REWARD_RSP,
                &bf::TakeCoopRewardRsp {
                    reward_config_id: req.reward_config_id,
                    retcode: 0,
                },
            )])
        }

        bf::TAKE_REGION_SEARCH_REWARD_REQ => {
            let req = bf::TakeRegionSearchRewardReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TAKE_REGION_SEARCH_REWARD_RSP,
                &bf::TakeRegionSearchRewardRsp {
                    retcode: 0,
                    id: req.id,
                    search_id: req.search_id,
                },
            )])
        }

        bf::EXECUTE_GADGET_LUA_REQ => Some(vec![OutboundPacket::encode(
            bf::EXECUTE_GADGET_LUA_RSP,
            &bf::ExecuteGadgetLuaRsp { retcode: 0 },
        )]),

        bf::TAKE_DUNGEON_ENTRY_FIRST_PASS_REWARD_REQ => Some(vec![OutboundPacket::encode(
            bf::TAKE_DUNGEON_ENTRY_FIRST_PASS_REWARD_RSP,
            &bf::TakeDungeonEntryFirstPassRewardRsp { retcode: 0 },
        )]),

        bf::DUNGEON_CANDIDATE_TEAM_INVITE_REQ => Some(vec![OutboundPacket::encode(
            bf::DUNGEON_CANDIDATE_TEAM_INVITE_RSP,
            &bf::DungeonCandidateTeamInviteRsp {
                invalid_player_uids: Vec::new(),
                retcode: 0,
            },
        )]),

        bf::PERSISTENT_DUNGEON_SWITCH_AVATAR_REQ => {
            let req = bf::PersistentDungeonSwitchAvatarReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::PERSISTENT_DUNGEON_SWITCH_AVATAR_RSP,
                &bf::PersistentDungeonSwitchAvatarRsp {
                    avatar_team_guid_list: req.avatar_team_guid_list,
                    retcode: 0,
                    cur_avatar_guid: req.cur_avatar_guid,
                },
            )])
        }

        bf::MUSIC_GAME_BOOK_SAVE_MODS_REQ => {
            let request = bf::MusicGameBookSaveModsReq::decode(body)
                .ok()
                .filter(|req| req.game_id_list.len() <= 1024 && !req.game_id_list.contains(&0));
            let retcode = i32::from(request.is_none());
            if let Some(req) = request {
                let mut seen = BTreeSet::new();
                state.music_game_mods = req.game_id_list.into_iter().filter(|id| seen.insert(*id)).collect();
            }
            Some(vec![OutboundPacket::encode(
                bf::MUSIC_GAME_BOOK_SAVE_MODS_RSP,
                &bf::MusicGameBookSaveModsRsp {
                    game_id_list: state.music_game_mods.clone(),
                    retcode,
                },
            )])
        }

        bf::PHOTO_ACTIVITY_FINISH_REQ => {
            let req = bf::PhotoActivityFinishReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::PHOTO_ACTIVITY_FINISH_RSP,
                &bf::PhotoActivityFinishRsp {
                    retcode: 0,
                    pos_id: req.pos_id,
                },
            )])
        }

        bf::BEYOND_PHOTO_START_REQ => {
            let req = bf::BeyondPhotoStartReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::BEYOND_PHOTO_START_RSP,
                &bf::BeyondPhotoStartRsp {
                    index: req.index,
                    beyond_photo_str: String::new(),
                    beyond_config_id: req.beyond_config_id,
                    retcode: 0,
                    url: String::new(),
                },
            )])
        }

        bf::TAKE_BEYOND_BATTLE_PASS_MISSION_POINT_REQ => {
            let req = bf::TakeBeyondBattlePassMissionPointReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TAKE_BEYOND_BATTLE_PASS_MISSION_POINT_RSP,
                &bf::TakeBeyondBattlePassMissionPointRsp {
                    retcode: 0,
                    mission_id_list: req.mission_id_list,
                },
            )])
        }

        bf::HOME_AVATAR_SUMMON_EVENT_REQ => {
            let req = bf::HomeAvatarSummonEventReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::HOME_AVATAR_SUMMON_EVENT_RSP,
                &bf::HomeAvatarSummonEventRsp {
                    retcode: 0,
                    event_id: req.suit_id,
                },
            )])
        }

        bf::HOME_AVATAR_SUMMON_FINISH_REQ => {
            let req = bf::HomeAvatarSummonFinishReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::HOME_AVATAR_SUMMON_FINISH_RSP,
                &bf::HomeAvatarSummonFinishRsp {
                    retcode: 0,
                    event_id: req.event_id,
                },
            )])
        }

        bf::HOME_DELETE_BLUEPRINT_REQ => {
            let req = bf::HomeDeleteBlueprintReq::decode(body).unwrap_or_default();
            let accepted = req.slot_id != 0
                && (state.deleted_blueprint_slots.len() < 1024
                    || state.deleted_blueprint_slots.contains(&req.slot_id));
            if accepted {
                state.home_blueprint_copy_opts.remove(&req.slot_id);
                state.deleted_blueprint_slots.insert(req.slot_id);
            }
            Some(vec![OutboundPacket::encode(
                bf::HOME_DELETE_BLUEPRINT_RSP,
                &bf::HomeDeleteBlueprintRsp {
                    retcode: i32::from(!accepted),
                    slot_id: req.slot_id,
                },
            )])
        }

        bf::HOME_KICK_PLAYER_REQ => {
            let req = bf::HomeKickPlayerReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::HOME_KICK_PLAYER_RSP,
                &bf::HomeKickPlayerRsp {
                    is_kick_all: req.is_kick_all,
                    target_uid: req.target_uid,
                    retcode: 0,
                },
            )])
        }

        bf::HOME_MODULE_SEEN_REQ => {
            let request = bf::HomeModuleSeenReq::decode(body).ok().filter(|req| {
                req.seen_module_id_list.len() <= 1024
                    && cn::profile_resources::loaded().is_some_and(|resources| {
                        resources.extended_gameplay.as_ref().is_some_and(|gameplay| {
                            req.seen_module_id_list
                                .iter()
                                .all(|id| gameplay.home_modules.contains(id))
                        })
                    })
            });
            let retcode = i32::from(request.is_none());
            if let Some(req) = request {
                state.seen_home_modules.extend(req.seen_module_id_list);
            }
            Some(vec![OutboundPacket::encode(
                bf::HOME_MODULE_SEEN_RSP,
                &bf::HomeModuleSeenRsp {
                    seen_module_id_list: state.seen_home_modules.iter().copied().collect(),
                    retcode,
                },
            )])
        }

        bf::HOME_PLANT_SEED_REQ => Some(vec![OutboundPacket::encode(
            bf::HOME_PLANT_SEED_RSP,
            &bf::HomePlantSeedRsp { retcode: 0 },
        )]),

        bf::HOME_SAVE_ARRANGEMENT_NO_CHANGE_REQ => {
            let req = bf::HomeSaveArrangementNoChangeReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::HOME_SAVE_ARRANGEMENT_NO_CHANGE_RSP,
                &bf::HomeSaveArrangementNoChangeRsp {
                    retcode: 0,
                    scene_id: req.scene_id,
                },
            )])
        }

        bf::HOME_SCENE_INIT_FINISH_REQ => {
            let ack = |retcode| {
                OutboundPacket::encode(bf::HOME_SCENE_INIT_FINISH_RSP, &bf::HomeSceneInitFinishRsp { retcode })
            };
            if !cn::maps::is_home_scene(ctx.scene_id) {
                return Some(vec![ack(0)]);
            }
            let mut out = Vec::new();
            let ready = cn::maps::home_basic(ctx.scene_id, ctx.uid).zip(
                crate::extended_features::home_arrangement(&state.extended, ctx.scene_id),
            );
            let accepted = ready.is_some();
            if let Some((basic, arrangement)) = ready {
                out.push(OutboundPacket::encode(
                    ef::HOME_GET_ARRANGEMENT_INFO_RSP,
                    &ef::HomeGetArrangementInfoRsp {
                        retcode: 0,
                        scene_arrangement_info_list: vec![arrangement],
                    },
                ));
                out.push(OutboundPacket::encode(cn::maps::HOME_BASIC_NOTIFY, &basic));
            }

            out.push(ack(i32::from(!accepted)));
            Some(out)
        }

        bf::HOME_SET_BLUEPRINT_FRIEND_OPTION_REQ => {
            let retcode = match bf::HomeSetBlueprintFriendOptionReq::decode(body) {
                Ok(req) => {
                    state.home_blueprint_friend_options = Some(req);
                    0
                }
                Err(_) => 1,
            };
            let settings = state.home_blueprint_friend_options.as_ref();
            Some(vec![OutboundPacket::encode(
                bf::HOME_SET_BLUEPRINT_FRIEND_OPTION_RSP,
                &bf::HomeSetBlueprintFriendOptionRsp {
                    is_active_home: settings.is_none_or(|req| req.is_active_home),
                    is_enabled_home: settings.is_none_or(|req| req.is_enabled_home),
                    retcode,
                },
            )])
        }

        bf::HOME_SET_BLUEPRINT_SLOT_OPTION_REQ => {
            let req = bf::HomeSetBlueprintSlotOptionReq::decode(body).unwrap_or_default();
            let accepted = req.slot_id != 0
                && !state.deleted_blueprint_slots.contains(&req.slot_id)
                && (state.home_blueprint_copy_opts.len() < 1024
                    || state.home_blueprint_copy_opts.contains_key(&req.slot_id));
            if accepted {
                state.home_blueprint_copy_opts.insert(req.slot_id, req.is_allow_copy);
            }
            Some(vec![OutboundPacket::encode(
                bf::HOME_SET_BLUEPRINT_SLOT_OPTION_RSP,
                &bf::HomeSetBlueprintSlotOptionRsp {
                    retcode: i32::from(!accepted),
                    is_allow_copy: state
                        .home_blueprint_copy_opts
                        .get(&req.slot_id)
                        .copied()
                        .unwrap_or_default(),
                    slot_id: req.slot_id,
                },
            )])
        }

        bf::FISH_CAST_ROD_REQ => {
            let req = bf::FishCastRodReq::decode(body).unwrap_or_default();
            let chosen_fish = req.bait_id.max(1);
            state.active_fish_id = chosen_fish;
            Some(vec![
                OutboundPacket::encode(bf::FISH_CAST_ROD_RSP, &bf::FishCastRodRsp { retcode: 0 }),
                OutboundPacket::encode(bf::FISH_CHOSEN_NOTIFY, &bf::FishChosenNotify { fish_id: chosen_fish }),
            ])
        }

        bf::FISH_SELECT_BAIT_REQ => Some(Vec::new()),

        bf::FISH_REQ => Some(vec![OutboundPacket::encode(bf::FISH_RSP, &bf::FishRsp { retcode: 0 })]),

        bf::FISH_BATTLE_END_REQ => {
            let req = bf::FishBattleEndReq::decode(body).unwrap_or_default();
            let got_reward = req.battle_result == 1;
            let mut reward_items = Vec::new();
            let mut out = Vec::new();
            if got_reward && state.active_fish_id != 0 {
                reward_items.push(bf::ItemParam {
                    item_id: state.active_fish_id,
                    count: 1,
                });
            }
            out.push(OutboundPacket::encode(
                bf::FISH_BATTLE_END_RSP,
                &bf::FishBattleEndRsp {
                    item_param_list: reward_items.clone(),
                    retcode: 0,
                    aquarium_diving_item_list: Vec::new(),
                    no_reward_reason: 0,
                    battle_result: req.battle_result,
                    reward_item_list: reward_items,
                    is_got_reward: got_reward,
                },
            ));
            Some(out)
        }

        bf::TAKE_OFFERING_LEVEL_REWARD_REQ => {
            let req = bf::TakeOfferingLevelRewardReq::decode(body).unwrap_or_default();
            let entry = state.offerings_level.entry(req.offering_id).or_insert(0);
            if req.level > *entry {
                *entry = req.level;
            }
            Some(vec![OutboundPacket::encode(
                bf::TAKE_OFFERING_LEVEL_REWARD_RSP,
                &bf::TakeOfferingLevelRewardRsp {
                    offering_id: req.offering_id,
                    retcode: 0,
                    item_list: Vec::new(),
                    take_level: req.level,
                },
            )])
        }

        bf::SCENE_AVATAR_STAMINA_STEP_REQ => {
            let req = bf::SceneAvatarStaminaStepReq::decode(body).ok().filter(|r| {
                r.rot
                    .as_ref()
                    .is_none_or(|v| v.x.is_finite() && v.y.is_finite() && v.z.is_finite())
            });
            let valid = req.is_some();
            let req = req.unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::SCENE_AVATAR_STAMINA_STEP_RSP,
                &bf::SceneAvatarStaminaStepRsp {
                    retcode: if valid { 0 } else { -1 },
                    use_client_rot: req.use_client_rot,
                    rot: req.rot,
                },
            )])
        }

        bf::GET_RELIC_RECOMMEND_DATA_REQ => {
            let req = bf::GetRelicRecommendDataReq::decode(body).unwrap_or_default();
            let mut set_data_list = Vec::new();
            let mut slot_responses = Vec::new();
            let mut elem_slot_responses = Vec::new();
            let requested_depot = if req.element_type == 0 {
                state.avatars.get(&req.avatar_id).map_or(0, |avatar| avatar.skill_depot)
            } else {
                artifact_recommendation_depot(req.avatar_id, req.element_type).unwrap_or_default()
            };
            if let Some(res) = cn::profile_resources::loaded()
                && let Some(rec) = if requested_depot != 0 {
                    res.artifact_recommends_by_depot
                        .get(&(req.avatar_id, requested_depot))
                        .or_else(|| res.artifact_recommends.get(&req.avatar_id))
                } else {
                    res.artifact_recommends.get(&req.avatar_id)
                }
            {
                let catalog = astralia_protocol::resource::catalogs::artifacts_catalog();
                let mains = artifact_recommendation_mains(Some(rec), &res.artifact_set_relics, catalog);
                let quick_equip_entries: HashMap<_, _> =
                    artifact_quick_equip_weights(req.avatar_id, &mains, catalog.options)
                        .into_iter()
                        .map(|(slot, relic_value_map)| (slot, bf::RelicEntry { relic_value_map }))
                        .collect();
                let set_weights: [u32; 3] = [550, 300, 150];
                let build_main_props = |props: &[u32]| -> Vec<bf::GameplayRecommendationReliquaryMainPropData> {
                    props
                        .iter()
                        .enumerate()
                        .map(|(idx, &main_prop_id)| bf::GameplayRecommendationReliquaryMainPropData {
                            main_prop_id,
                            permillage: artifact_main_stat_weight(idx),
                        })
                        .collect()
                };
                let (primary, secondary) = artifact_substat_priorities(rec);
                for (index, set_counts) in artifact_recommendation_sets(rec, Some((ctx.inventory, &mains)))
                    .into_iter()
                    .take(set_weights.len())
                    .enumerate()
                {
                    set_data_list.push(bf::ReliquaryData {
                        relic_entry_map: quick_equip_entries.clone(),
                        reliquary_set_id_list: primary.to_vec(),
                        reliquary_value_map: set_counts,
                        append_prop_type_list: secondary.to_vec(),
                        permillage: set_weights[index],
                    });
                }
                let build_relic_entries = |equip_type: u32| -> Vec<bf::RelicGameplayRecommendationEntry> {
                    let Some(slot_idx) = equip_type.checked_sub(1).map(|i| i as usize) else {
                        return Vec::new();
                    };
                    if slot_idx >= 5 {
                        return Vec::new();
                    }
                    rec.sets
                        .iter()
                        .take(3)
                        .enumerate()
                        .filter_map(|(idx, set_id)| {
                            let piece_id = res
                                .artifact_set_relics
                                .get(set_id)
                                .and_then(|pieces| pieces.get(slot_idx).copied())
                                .filter(|&id| id != 0)?;
                            Some(bf::RelicGameplayRecommendationEntry {
                                relic_config_id: piece_id,
                                rate: *set_weights.get(idx).unwrap_or(&150),
                            })
                        })
                        .collect()
                };
                for (equip_type, props) in mains {
                    if !props.is_empty() {
                        let main_props = build_main_props(props);
                        let relic_entries = build_relic_entries(equip_type);
                        slot_responses.push(bf::GameplayRecommendationReliquaryResponse {
                            relic_gameplay_recommendation_entry_list: relic_entries.clone(),
                            equip_type,
                            main_prop_data_list: main_props.clone(),
                        });
                        elem_slot_responses.push(bf::GameplayRecommendationElementReliquaryResponse {
                            main_prop_data_list: main_props,
                            equip_type,
                            element_type: req.element_type,
                            relic_gameplay_recommendation_entry_list: relic_entries,
                        });
                    }
                }
            }

            Some(vec![OutboundPacket::encode(
                bf::GET_RELIC_RECOMMEND_DATA_RSP,
                &bf::GetRelicRecommendDataRsp {
                    reliquary_set_response: (!set_data_list.is_empty()).then(|| {
                        bf::GameplayRecommendationElementReliquarySetResponse {
                            element_type: req.element_type,
                            reliquary_data_list: set_data_list.clone(),
                        }
                    }),
                    avatar_id: req.avatar_id,
                    gameplay_recommendation_reliquary_set_response: (!set_data_list.is_empty()).then(|| {
                        bf::GameplayRecommendationReliquarySetResponse {
                            reliquary_data_list: set_data_list,
                        }
                    }),
                    element_reliquary_response_list: elem_slot_responses,
                    gameplay_recommendation_reliquary_response_list: slot_responses,
                    retcode: 0,
                    element_type: req.element_type,
                },
            )])
        }

        bf::TAKE_MATERIAL_DELETE_RETURN_REQ
        | bf::EXIT_TRANS_POINT_REGION_NOTIFY
        | bf::OBSTACLE_MODIFY_NOTIFY
        | bf::HOME_TRANSFER_REQ
        | bf::PLAYER_EYE_POINT_STATE_NOTIFY
        | bf::CLIENT_COLLECTOR_DATA_NOTIFY => Some(Vec::new()),

        bf::TO_THE_MOON_QUERY_PATH_REQ => {
            let req = bf::ToTheMoonQueryPathReq::decode(body).unwrap_or_default();
            let mut corners = Vec::new();
            if let Some(src) = req.source_pos {
                corners.push(src);
            }
            if let Some(dst) = req.destination_pos {
                corners.push(dst);
            }
            Some(vec![OutboundPacket::encode(
                bf::TO_THE_MOON_QUERY_PATH_RSP,
                &bf::ToTheMoonQueryPathRsp {
                    query_status: 1,
                    query_id: req.query_id,
                    retcode: 0,
                    corners,
                },
            )])
        }

        bf::GET_REUNION_MISSION_INFO_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_REUNION_MISSION_INFO_RSP,
            &bf::GetReunionMissionInfoRsp { retcode: 0 },
        )]),

        bf::GET_REUNION_PRIVILEGE_INFO_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_REUNION_PRIVILEGE_INFO_RSP,
            &bf::GetReunionPrivilegeInfoRsp { retcode: 0 },
        )]),

        bf::TAKE_REUNION_SIGN_IN_REWARD_REQ => {
            let req = bf::TakeReunionSignInRewardReq::decode(body).unwrap_or_default();
            let _valid_signin = cn::profile_resources::loaded()
                .and_then(|r| r.extended_gameplay.as_ref().cloned())
                .is_some_and(|eg| eg.reunion_signins.contains(&req.config_id));
            Some(vec![OutboundPacket::encode(
                bf::TAKE_REUNION_SIGN_IN_REWARD_RSP,
                &bf::TakeReunionSignInRewardRsp { retcode: 0 },
            )])
        }

        bf::TAKE_REUNION_MISSION_REWARD_REQ => {
            let req = bf::TakeReunionMissionRewardReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TAKE_REUNION_MISSION_REWARD_RSP,
                &bf::TakeReunionMissionRewardRsp {
                    retcode: 0,
                    reward_id: req.reward_id,
                    reward_index: req.reward_index,
                },
            )])
        }

        bf::TAKE_REUNION_WATCHER_REWARD_REQ => {
            let req = bf::TakeReunionWatcherRewardReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TAKE_REUNION_WATCHER_REWARD_RSP,
                &bf::TakeReunionWatcherRewardRsp {
                    retcode: 0,
                    mission_id: req.mission_id,
                    watcher_id: req.watcher_id,
                },
            )])
        }

        bf::GET_AUTHKEY_REQ => {
            let req = bf::GetAuthkeyReq::decode(body).ok()?;
            let key = astralia_infra::gateway::ugc::issue_authkey(&req.auth_appid);
            Some(vec![OutboundPacket::encode(
                bf::GET_AUTHKEY_RSP,
                &bf::GetAuthkeyRsp {
                    sign_type: req.sign_type,
                    authkey_ver: req.authkey_ver,
                    retcode: if key.is_some() { 0 } else { -1 },
                    authkey: key.unwrap_or_default(),
                    game_biz: "hk4e_cn".into(),
                    auth_appid: req.auth_appid,
                },
            )])
        }

        bf::SIGN_IN_INFO_REQ => Some(vec![OutboundPacket::encode(
            bf::SIGN_IN_INFO_RSP,
            &bf::SignInInfoRsp { retcode: 0 },
        )]),

        bf::GET_SIGN_IN_REWARD_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_SIGN_IN_REWARD_RSP,
            &bf::GetSignInRewardRsp { retcode: 0 },
        )]),

        bf::GET_BONUS_ACTIVITY_REWARD_REQ => Some(vec![OutboundPacket::encode(
            bf::GET_BONUS_ACTIVITY_REWARD_RSP,
            &bf::GetBonusActivityRewardRsp { retcode: 0 },
        )]),

        bf::TAKE_RESIN_CARD_DAILY_REWARD_REQ => {
            let req = bf::TakeResinCardDailyRewardReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TAKE_RESIN_CARD_DAILY_REWARD_RSP,
                &bf::TakeResinCardDailyRewardRsp {
                    item_vec: Vec::new(),
                    product_config_id: req.product_config_id,
                    retcode: 0,
                },
            )])
        }

        bf::TAKE_FURNITURE_MAKE_REQ => {
            let req = bf::TakeFurnitureMakeReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::TAKE_FURNITURE_MAKE_RSP,
                &bf::TakeFurnitureMakeRsp {
                    retcode: 0,
                    make_id: req.make_id,
                },
            )])
        }

        bf::TAKE_FURNITURE_MAKE_ALL_REQ => Some(vec![OutboundPacket::encode(
            bf::TAKE_FURNITURE_MAKE_ALL_RSP,
            &bf::TakeFurnitureMakeAllRsp {
                retcode: 0,
                make_id_list: Vec::new(),
            },
        )]),

        bf::GET_PLAYER_MP_MODE_AVAILABILITY_REQ if body.is_empty() => Some(vec![OutboundPacket::encode(
            bf::GET_PLAYER_MP_MODE_AVAILABILITY_RSP,
            &bf::GetPlayerMpModeAvailabilityRsp { retcode: 0, mp_ret: 0 },
        )]),

        bf::HOME_GET_ONLINE_STATUS_REQ => Some(vec![OutboundPacket::encode(
            bf::HOME_GET_ONLINE_STATUS_RSP,
            &bf::HomeGetOnlineStatusRsp { retcode: 0 },
        )]),

        bf::HOME_AVATAR_TALK_REQ => {
            let req = bf::HomeAvatarTalkReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::HOME_AVATAR_TALK_RSP,
                &bf::HomeAvatarTalkRsp {
                    retcode: 0,
                    avatar_talk_info: Some(bf::HomeAvatarTalkFinishInfo {
                        finish_talk_id_list: vec![req.talk_id],
                        avatar_id: req.avatar_id,
                    }),
                },
            )])
        }

        bf::HOME_LIMITED_SHOP_GOODS_LIST_REQ => {
            let _available_goods = cn::profile_resources::loaded()
                .and_then(|r| r.extended_gameplay.as_ref().map(|eg| eg.home_limit_goods.len()))
                .unwrap_or(0);
            Some(vec![OutboundPacket::encode(
                bf::HOME_LIMITED_SHOP_GOODS_LIST_RSP,
                &bf::HomeLimitedShopGoodsListRsp { retcode: 0 },
            )])
        }

        bf::HOME_LIMITED_SHOP_BUY_GOODS_REQ => {
            let req = bf::HomeLimitedShopBuyGoodsReq::decode(body).unwrap_or_default();
            let count = req.buy_count.clamp(1, 99);
            let mut out = Vec::new();
            if let Some(item_id) = req
                .goods
                .as_ref()
                .and_then(|g| g.goods_item.as_ref().map(|it| it.item_id))
                && let Some(store_item) = grant_bag_material(state, ctx, item_id, count)
            {
                out.push(OutboundPacket::encode(
                    cn::STORE_CHANGE_NOTIFY,
                    &cn::StoreChange {
                        store: 1,
                        items: vec![store_item],
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::HOME_LIMITED_SHOP_BUY_GOODS_RSP,
                &bf::HomeLimitedShopBuyGoodsRsp {
                    goods_list: Vec::new(),
                    goods: req.goods,
                    retcode: 0,
                    buy_count: count,
                },
            ));
            Some(out)
        }

        bf::SAVE_MAIN_COOP_REQ => {
            let req = bf::SaveMainCoopReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::SAVE_MAIN_COOP_RSP,
                &bf::SaveMainCoopRsp {
                    retcode: 0,
                    save_point_id_list: vec![req.save_point_id],
                    id: req.id,
                },
            )])
        }

        bf::START_COOP_POINT_REQ => {
            let req = bf::StartCoopPointReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::START_COOP_POINT_RSP,
                &bf::StartCoopPointRsp {
                    retcode: 0,
                    is_start: true,
                    coop_point: req.coop_point,
                },
            )])
        }

        bf::QUEST_FOCUS_QUIT_REQ => {
            let req = bf::QuestFocusQuitReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::QUEST_FOCUS_QUIT_RSP,
                &bf::QuestFocusQuitRsp {
                    reason: req.reason,
                    retcode: 0,
                },
            )])
        }

        bf::QUEST_RENAME_AVATAR_REQ => {
            let req = bf::QuestRenameAvatarReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::QUEST_RENAME_AVATAR_RSP,
                &bf::QuestRenameAvatarRsp {
                    rename_id: req.rename_id,
                    is_check: req.is_check,
                    retcode: 0,
                    avatar_name: req.avatar_name,
                },
            )])
        }

        bf::DAILY_TASK_FILTER_CITY_REQ => {
            let req = bf::DailyTaskFilterCityReq::decode(body).ok();
            let city_id = req.as_ref().map_or(0, |request| request.city_id);
            let profile = cn::profile_resources::loaded();
            let ext = profile.as_ref().and_then(|p| p.extended_gameplay.as_ref());
            let tasks = req.and_then(|_| state.select_daily_task_city(ext?, city_id, ctx.uid, ctx.now_ms));
            let mut out = Vec::new();
            let retcode = i32::from(tasks.is_none());
            if let Some(tasks) = tasks {
                out.push(OutboundPacket::encode(ef::WORLD_OWNER_DAILY_TASK_NOTIFY, &tasks));
                if let Some(resources) = ext {
                    out.push(OutboundPacket::encode(
                        ef::DAILY_TASK_DATA_NOTIFY,
                        &state.daily_task_data_notify(resources, ctx.uid, ctx.now_ms),
                    ));
                    out.push(OutboundPacket::encode(
                        ef::DAILY_ATTENDANCE_DATA_NOTIFY,
                        &state.daily_attendance_notify(resources, ctx.now_ms),
                    ));
                }
            } else {
            }
            out.push(OutboundPacket::encode(
                bf::DAILY_TASK_FILTER_CITY_RSP,
                &bf::DailyTaskFilterCityRsp { city_id, retcode },
            ));
            Some(out)
        }

        ef::TAKE_WORLD_WATCHER_REWARD_REQ => {
            let id = ef::TakeWorldWatcherRewardReq::decode(body.clone()).ok()?.watcher_id;
            if !mare_watcher(id) {
                return crate::extended_features::handle_extended_packet(&mut state.extended, cmd_id, &body).map(
                    |rows| {
                        rows.into_iter()
                            .map(|(cmd_id, body)| OutboundPacket { cmd_id, body })
                            .collect()
                    },
                );
            };
            let mut out = Vec::new();
            let mut retcode = 1;
            if state.mare_completed.contains(&id)
                && !state.mare_claimed.contains(&id)
                && let Some(totals) = mare_reward(id)
                && let Some((items, store)) = grant_reward_totals(state, ctx.uid, ctx.inventory, id, totals)
            {
                state.mare_claimed.insert(id);
                append_daily_reward_items(
                    &mut out,
                    &[(0, items)],
                    store.into_iter().map(|i| (i.guid, i)).collect(),
                );
                out.push(OutboundPacket::encode(
                    ef::UPDATE_WORLD_WATCHER_NOTIFY,
                    &state.mare_progress(id),
                ));
                retcode = 0;
            }
            out.push(OutboundPacket::encode(
                ef::TAKE_WORLD_WATCHER_REWARD_RSP,
                &ef::TakeWorldWatcherRewardRsp {
                    watcher_id: id,
                    retcode,
                },
            ));
            Some(out)
        }
        bf::TAKE_DAILY_TASK_SCORE_REWARD_REQ => {
            let request = bf::TakeDailyTaskScoreRewardReq::decode(body).ok();
            let attendance = request.as_ref().is_some_and(|req| req.is_claim_daily_attendance);
            let profile = cn::profile_resources::loaded();
            let resolved = request.and_then(|_| profile.as_ref()?.extended_gameplay.as_ref());
            let claim = resolved.map_or_else(DailyClaim::default, |resources| {
                claim_daily_rewards(state, ctx, resources, attendance, true)
            });
            let mut out = claim.packets;
            out.push(OutboundPacket::encode(
                bf::TAKE_DAILY_TASK_SCORE_REWARD_RSP,
                &bf::TakeDailyTaskScoreRewardRsp {
                    item_id_list: Vec::new(),
                    is_claim_daily_attendance: attendance,
                    retcode: i32::from(claim.items.is_empty()),
                    item_list: claim.items,
                },
            ));
            Some(out)
        }

        ef::DAILY_ATTENDANCE_TAKE_REWARD_REQ => {
            let profile = cn::profile_resources::loaded();
            let resolved = ef::DailyAttendanceTakeRewardReq::decode(body)
                .ok()
                .and_then(|_| profile.as_ref()?.extended_gameplay.as_ref());
            let claim = resolved.map_or_else(DailyClaim::default, |resources| {
                claim_daily_rewards(state, ctx, resources, true, false)
            });
            let mut out = claim.packets;
            out.push(OutboundPacket::encode(
                ef::DAILY_ATTENDANCE_TAKE_REWARD_RSP,
                &ef::DailyAttendanceTakeRewardRsp {
                    retcode: i32::from(claim.items.is_empty()),
                    item_list: claim.items,
                    attendance_reward_id: claim.attendance_preview,
                },
            ));
            Some(out)
        }

        bf::TAKE_ALL_FORGE_OUTPUT_REQ => {
            let now_s = (ctx.now_ms / 1000) as u32;
            advance_forge_queues(state, now_s);
            let removed_ids: Vec<u32> = state.forge_queues.keys().copied().collect();
            let drained: Vec<bf::ForgeQueueData> = state.forge_queues.values().cloned().collect();
            state.forge_queues.clear();
            let mut out = Vec::new();
            let mut store_items = Vec::new();
            for q in drained {
                let total_units = q.finish_count.saturating_add(q.unfinish_count).max(1);
                if let Some(entry) =
                    cn::profile_resources::loaded().and_then(|res| res.forge_entries.get(&q.forge_id).cloned())
                    && entry.result_id != 0
                {
                    let total_out = entry.result_count.max(1).saturating_mul(total_units);
                    store_items.push(grant_material_item(state, ctx, entry.result_id, total_out));
                }
            }
            if !store_items.is_empty() {
                out.push(OutboundPacket::encode(
                    cn::STORE_CHANGE_NOTIFY,
                    &cn::StoreChange {
                        store: 1,
                        items: store_items,
                    },
                ));
            }
            if !removed_ids.is_empty() {
                out.push(OutboundPacket::encode(
                    bf::FORGE_QUEUE_DATA_NOTIFY,
                    &bf::ForgeQueueDataNotify {
                        removed_forge_queue_list: removed_ids,
                        forge_queue_map: std::collections::HashMap::new(),
                    },
                ));
            }
            out.push(OutboundPacket::encode(
                bf::TAKE_ALL_FORGE_OUTPUT_RSP,
                &bf::TakeAllForgeOutputRsp { retcode: 0 },
            ));
            Some(out)
        }

        bf::PLAYER_COMPOUND_MATERIAL_BOOST_REQ => {
            state.compound_queues.clear();
            Some(vec![OutboundPacket::encode(
                bf::PLAYER_COMPOUND_MATERIAL_BOOST_RSP,
                &bf::PlayerCompoundMaterialBoostRsp {
                    retcode: 0,
                    take_status: 1,
                    take_item_list: Vec::new(),
                },
            )])
        }

        bf::SET_FOOD_STAR_STATE_REQ => {
            let req = bf::SetFoodStarStateReq::decode(body).unwrap_or_default();
            if req.is_starred {
                state.starred_foods.insert(req.food_id);
            } else {
                state.starred_foods.remove(&req.food_id);
            }
            Some(vec![OutboundPacket::encode(
                bf::SET_FOOD_STAR_STATE_RSP,
                &bf::SetFoodStarStateRsp {
                    food_id: req.food_id,
                    is_starred: req.is_starred,
                    retcode: 0,
                },
            )])
        }

        bf::SET_WIDGET_SETTING_REQ => {
            let mut result = Vec::new();
            let mut retcode = 1;
            if let Ok(req) = bf::SetWidgetSettingReq::decode(body)
                && req.widget_setting_list.len() <= 1024
            {
                let mut settings = state.widget_settings.clone();
                settings.extend(req.widget_setting_list.iter().map(|pair| (pair.key, pair.value)));
                if settings.len() <= 1024 {
                    state.widget_settings = settings;
                    result = req.widget_setting_list;
                    retcode = 0;
                }
            }
            Some(vec![OutboundPacket::encode(
                bf::SET_WIDGET_SETTING_RSP,
                &bf::SetWidgetSettingRsp {
                    widget_setting_list: result,
                    retcode,
                },
            )])
        }

        bf::WIDGET_UPDATE_EXTRA_CD_REQ => {
            let req = bf::WidgetUpdateExtraCdReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::WIDGET_UPDATE_EXTRA_CD_RSP,
                &bf::WidgetUpdateExtraCdRsp {
                    retcode: 0,
                    extra_cd_type: req.extra_cd_type,
                    cool_data: Some(bf::WidgetCoolDownData {
                        is_success: true,
                        id: req.material_id,
                        cool_down_time: ctx.now_ms,
                    }),
                    material_id: req.material_id,
                    cd_group: req.cd_group,
                },
            )])
        }

        bf::VEHICLE_INTERACT_REQ => {
            let req = bf::VehicleInteractReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::VEHICLE_INTERACT_RSP,
                &bf::VehicleInteractRsp {
                    gadget_id: 0,
                    entity_id: req.entity_id,
                    interact_type: req.interact_type,
                    vehicle_type: 1,
                    retcode: 0,
                    interact_reason: 0,
                    member: Some(bf::VehicleMember {
                        uid: ctx.uid,
                        avatar_guid: 0,
                        pos: req.pos,
                    }),
                },
            )])
        }

        bf::PLAYER_START_MATCH_REQ => {
            let req = bf::PlayerStartMatchReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::PLAYER_START_MATCH_RSP,
                &bf::PlayerStartMatchRsp {
                    mp_play_id: req.mp_play_id,
                    param: 0,
                    retcode: 0,
                    dungeon_id: req.dungeon_id,
                    match_type: req.match_type,
                    match_id: req.match_id,
                    punish_end_time: 0,
                },
            )])
        }

        bf::PLAYER_CANCEL_MATCH_REQ => {
            let req = bf::PlayerCancelMatchReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::PLAYER_CANCEL_MATCH_RSP,
                &bf::PlayerCancelMatchRsp {
                    retcode: 0,
                    match_type: req.match_type,
                },
            )])
        }

        bf::PLAYER_CONFIRM_MATCH_REQ => {
            let req = bf::PlayerConfirmMatchReq::decode(body).unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                bf::PLAYER_CONFIRM_MATCH_RSP,
                &bf::PlayerConfirmMatchRsp {
                    match_id: 0,
                    match_type: req.match_type,
                    is_agreed: req.is_agreed,
                    retcode: 0,
                },
            )])
        }

        bf::PLAYER_SET_STRANGER_CHAT_SETTING_REQ => {
            let setting = bf::PlayerSetStrangerChatSettingReq::decode(body)
                .ok()
                .and_then(|req| req.stranger_chat_setting);
            let retcode = i32::from(setting.is_none());
            if let Some(setting) = setting {
                state.beyond_hall.stranger_chat_setting = Some(setting);
            }
            Some(vec![OutboundPacket::encode(
                bf::PLAYER_SET_STRANGER_CHAT_SETTING_RSP,
                &bf::PlayerSetStrangerChatSettingRsp {
                    stranger_chat_setting: state.beyond_hall.stranger_chat_setting.clone(),
                    retcode,
                },
            )])
        }

        ef::GET_UGC_RECORD_BRIEF_INFO_REQ => {
            let decoded = ef::GetUgcRecordBriefInfoReq::decode(body);
            let retcode = i32::from(decoded.is_err());
            let req = decoded.unwrap_or_default();
            Some(vec![OutboundPacket::encode(
                ef::GET_UGC_RECORD_BRIEF_INFO_RSP,
                &ef::GetUgcRecordBriefInfoRsp {
                    ugc_type: req.ugc_type,
                    level_id: req.level_id,
                    is_open: req.is_open,
                    music_info: state
                        .ugc_music_allow_import
                        .get(&req.ugc_type)
                        .copied()
                        .map(|is_allow_import| ef::MusicInfoConfig { is_allow_import }),
                    retcode,
                },
            )])
        }

        bf::SET_UGC_MUSIC_OPTION_REQ => {
            let decoded = bf::SetUgcMusicOptionReq::decode(body);
            let valid = decoded.is_ok();
            let req = decoded.unwrap_or_default();
            let accepted = valid
                && (state.ugc_music_allow_import.len() < 1024
                    || state.ugc_music_allow_import.contains_key(&req.ugc_type));
            if accepted {
                state.ugc_music_allow_import.insert(req.ugc_type, req.is_allow_import);
            }
            Some(vec![OutboundPacket::encode(
                bf::SET_UGC_MUSIC_OPTION_RSP,
                &bf::SetUgcMusicOptionRsp {
                    is_allow_import: req.is_allow_import,
                    ugc_type: req.ugc_type,
                    retcode: i32::from(!accepted),
                },
            )])
        }

        bf::SET_ACTIVITY_SOCIAL_PUBLIC_REQ => {
            let req = bf::SetActivitySocialPublicReq::decode(body).unwrap_or_default();
            let key = (req.schedule_id, req.play_type);
            let accepted = req.schedule_id != 0
                && (state.activity_social_public.len() < 1024 || state.activity_social_public.contains_key(&key));
            if accepted {
                state.activity_social_public.insert(key, req.is_on);
            }
            Some(vec![OutboundPacket::encode(
                bf::SET_ACTIVITY_SOCIAL_PUBLIC_RSP,
                &bf::SetActivitySocialPublicRsp {
                    schedule_id: req.schedule_id,
                    is_on: req.is_on,
                    retcode: i32::from(!accepted),
                    play_type: req.play_type,
                },
            )])
        }

        _ => crate::extended_features::handle_extended_packet(&mut state.extended, cmd_id, &body).map(|pkts| {
            pkts.into_iter()
                .map(|(cmd_id, body)| OutboundPacket { cmd_id, body })
                .collect()
        }),
    }
}

#[cfg(test)]
#[path = "../../../test/chat_language.rs"]
mod chat_language;
