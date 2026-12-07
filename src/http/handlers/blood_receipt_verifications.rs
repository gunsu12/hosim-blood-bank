use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::actions::blood_stock::verify_blood_receipt;
use crate::http::handlers::blood_receipts;
use crate::models::{BloodReceipt, BloodReceiptPolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>, blood_receipt: BloodReceipt) -> laravel::Result<Redirect> {
    user.authorize(BloodReceiptPolicy::verify, &blood_receipt).await?;

    let receipt_id = blood_receipt.id;
    let receipt_number = blood_receipt.receipt_number.clone();
    let summary = verify_blood_receipt(blood_receipt, &user).await?;

    let message = if summary.kept_quarantined > 0 {
        format!(
            "Penerimaan \"{receipt_number}\" diverifikasi: {} kantong dirilis ke Available, {} kantong tetap Karantina karena syarat mutu/suhu.",
            summary.released, summary.kept_quarantined
        )
    } else {
        format!(
            "Penerimaan \"{receipt_number}\" diverifikasi: {} kantong dirilis menjadi Available.",
            summary.released
        )
    };

    inertia::flash("toast", message)?;

    Ok(redirect!(blood_receipts::show, receipt_id))
}
