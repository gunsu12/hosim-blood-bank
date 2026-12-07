use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan, civil::Date};
use serde::Serialize;

use crate::models::{
    AboGroup, BloodComponent, BloodReceipt, BloodReceiptStatus, BloodUnit, BloodUnitMovement, BloodUnitMovementType,
    BloodUnitStatus, Rhesus, SystemSetting, User,
};

#[derive(Serialize)]
struct DashboardKpis {
    total_available: usize,
    pending_verification_units: u64,
    pending_receipts: u64,
    return_due_soon_count: usize,
    near_expiry_count: usize,
    critical_blood_groups_count: usize,
    min_stock_threshold: i32,
    return_due_warning_days: i32,
    expiry_warning_days: i32,
}

#[derive(Serialize)]
struct BloodGroupStockItem {
    abo_group: AboGroup,
    rhesus: Rhesus,
    label: &'static str,
    count: usize,
    status: &'static str,
}

#[derive(Serialize)]
struct ComponentStockItem {
    id: Uuid,
    code: String,
    name: String,
    count: usize,
    min_stock_threshold: i32,
}

#[derive(Serialize)]
struct PriorityAlertItem {
    id: Uuid,
    bag_number: String,
    division_code: String,
    blood_group_label: String,
    component_code: String,
    storage_name: Option<String>,
    return_due_date: Option<Date>,
    expires_at: Timestamp,
    alert_kind: &'static str,
}

#[derive(Serialize)]
struct RecentMovementItem {
    id: Uuid,
    blood_unit_id: Uuid,
    bag_number: String,
    blood_group_label: String,
    action_type: BloodUnitMovementType,
    to_status: BloodUnitStatus,
    actor_name: String,
    occurred_at: Timestamp,
    reason: Option<String>,
}

const BLOOD_GROUPS: &[(AboGroup, Rhesus, &str)] = &[
    (AboGroup::A, Rhesus::Positive, "A+"),
    (AboGroup::A, Rhesus::Negative, "A-"),
    (AboGroup::B, Rhesus::Positive, "B+"),
    (AboGroup::B, Rhesus::Negative, "B-"),
    (AboGroup::Ab, Rhesus::Positive, "AB+"),
    (AboGroup::Ab, Rhesus::Negative, "AB-"),
    (AboGroup::O, Rhesus::Positive, "O+"),
    (AboGroup::O, Rhesus::Negative, "O-"),
];

fn format_abo_rh(abo: AboGroup, rhesus: Rhesus) -> String {
    let abo_str = match abo {
        AboGroup::A => "A",
        AboGroup::B => "B",
        AboGroup::Ab => "AB",
        AboGroup::O => "O",
    };
    let rh_str = match rhesus {
        Rhesus::Positive => "+",
        Rhesus::Negative => "-",
    };
    format!("{abo_str}{rh_str}")
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let can_view_stock = user.has_permission("blood_units.view").await?;
    let can_view_receipts = user.has_permission("blood_receipts.view").await?;

    if !can_view_stock {
        return Ok(inertia::render(
            "Dashboard",
            props! {
                user,
                can_view_stock => false,
                can_view_receipts,
                kpis => None::<DashboardKpis>,
                blood_group_stock => Vec::<BloodGroupStockItem>::new(),
                component_stock => Vec::<ComponentStockItem>::new(),
                priority_alerts => Vec::<PriorityAlertItem>::new(),
                recent_movements => Vec::<RecentMovementItem>::new(),
            },
        ));
    }

    let settings = SystemSetting::current().await?;
    let now = laravel::now();
    let today = now.date();
    let return_due_cutoff = today
        .checked_add(i64::from(settings.return_due_warning_days).days())
        .unwrap_or(today);
    let expiry_cutoff = now
        .checked_add(i64::from(settings.expiry_warning_days).days())
        .map(|dt| dt.timestamp())
        .unwrap_or(now.timestamp());

    let available_units = BloodUnit::query()
        .with((BloodUnit::blood_component, BloodUnit::storage))
        .filter(BloodUnit::status.eq(BloodUnitStatus::Available))
        .order_by(BloodUnit::expires_at)
        .get()
        .await?;

    let pending_verification_units = BloodUnit::query()
        .filter(BloodUnit::status.eq(BloodUnitStatus::Quarantined))
        .count()
        .await?;

    let pending_receipts = if can_view_receipts {
        BloodReceipt::query()
            .filter(BloodReceipt::status.eq(BloodReceiptStatus::Draft))
            .count()
            .await?
    } else {
        0
    };

    let active_components = BloodComponent::query()
        .filter(BloodComponent::is_active.eq(true))
        .order_by(BloodComponent::code)
        .get()
        .await?;

    let movements = BloodUnitMovement::query()
        .with((BloodUnitMovement::blood_unit, BloodUnitMovement::actor))
        .order_by(BloodUnitMovement::occurred_at.desc())
        .order_by(BloodUnitMovement::created_at.desc())
        .limit(10)
        .get()
        .await?;

    let mut group_counts: HashMap<(AboGroup, Rhesus), usize> = HashMap::new();
    let mut component_counts: HashMap<Uuid, usize> = HashMap::new();
    let mut return_due_soon_count = 0;
    let mut near_expiry_count = 0;
    let mut alert_candidates: Vec<(Date, PriorityAlertItem)> = Vec::new();

    for unit in &available_units {
        *group_counts.entry((unit.abo_group, unit.rhesus)).or_insert(0) += 1;
        *component_counts.entry(unit.blood_component_id).or_insert(0) += 1;

        let is_return_due = unit.return_due_date.is_some_and(|date| date <= return_due_cutoff);
        let is_near_expiry = unit.expires_at <= expiry_cutoff;

        if is_return_due {
            return_due_soon_count += 1;
        }
        if is_near_expiry {
            near_expiry_count += 1;
        }

        if is_return_due || is_near_expiry {
            let expires_date = unit.expires_at.in_tz("UTC")?.date();
            let sort_date = match unit.return_due_date {
                Some(ret) if is_return_due => ret.min(expires_date),
                _ => expires_date,
            };
            let alert_kind = if is_return_due && unit.return_due_date.is_some_and(|d| d < today) {
                "return_overdue"
            } else if is_return_due {
                "return_due"
            } else if unit.expires_at <= now.timestamp() {
                "expired"
            } else {
                "near_expiry"
            };

            alert_candidates.push((
                sort_date,
                PriorityAlertItem {
                    id: unit.id,
                    bag_number: unit.bag_number.clone(),
                    division_code: unit.division_code.clone(),
                    blood_group_label: format_abo_rh(unit.abo_group, unit.rhesus),
                    component_code: unit.blood_component.code.clone(),
                    storage_name: unit.storage.as_ref().map(|storage| storage.name.clone()),
                    return_due_date: unit.return_due_date,
                    expires_at: unit.expires_at,
                    alert_kind,
                },
            ));
        }
    }

    alert_candidates.sort_by_key(|(sort_date, _)| *sort_date);
    let priority_alerts: Vec<PriorityAlertItem> = alert_candidates.into_iter().take(8).map(|(_, item)| item).collect();

    let min_threshold = settings.default_min_stock_threshold.max(0) as usize;
    let mut critical_blood_groups_count = 0;

    let blood_group_stock: Vec<BloodGroupStockItem> = BLOOD_GROUPS
        .iter()
        .map(|&(abo_group, rhesus, label)| {
            let count = group_counts.get(&(abo_group, rhesus)).copied().unwrap_or(0);
            let status = if count == 0 {
                "empty"
            } else if count < min_threshold {
                critical_blood_groups_count += 1;
                "critical"
            } else {
                "safe"
            };

            BloodGroupStockItem {
                abo_group,
                rhesus,
                label,
                count,
                status,
            }
        })
        .collect();

    let component_stock: Vec<ComponentStockItem> = active_components
        .into_iter()
        .map(|component| ComponentStockItem {
            count: component_counts.get(&component.id).copied().unwrap_or(0),
            id: component.id,
            code: component.code,
            name: component.name,
            min_stock_threshold: component.min_stock_threshold,
        })
        .collect();

    let recent_movements: Vec<RecentMovementItem> = movements
        .into_iter()
        .map(|movement| RecentMovementItem {
            id: movement.id,
            blood_unit_id: movement.blood_unit_id,
            bag_number: movement.blood_unit.bag_number.clone(),
            blood_group_label: format_abo_rh(movement.blood_unit.abo_group, movement.blood_unit.rhesus),
            action_type: movement.action_type,
            to_status: movement.to_status,
            actor_name: movement.actor.name.clone(),
            occurred_at: movement.occurred_at,
            reason: movement.reason,
        })
        .collect();

    let kpis = DashboardKpis {
        total_available: available_units.len(),
        pending_verification_units,
        pending_receipts,
        return_due_soon_count,
        near_expiry_count,
        critical_blood_groups_count,
        min_stock_threshold: settings.default_min_stock_threshold,
        return_due_warning_days: settings.return_due_warning_days,
        expiry_warning_days: settings.expiry_warning_days,
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            user,
            can_view_stock => true,
            can_view_receipts,
            kpis => Some(kpis),
            blood_group_stock,
            component_stock,
            priority_alerts,
            recent_movements,
        },
    ))
}
