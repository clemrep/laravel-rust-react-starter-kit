use laravel::str;
use qrcode::QrCode;
use qrcode::render::svg;
use totp_rs::{Builder, Secret, Totp};

const RECOVERY_CODE_COUNT: usize = 8;

pub fn generate_secret() -> String {
    Secret::generate().to_base32()
}

pub fn generate_recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODE_COUNT).map(|_| recovery_code()).collect()
}

pub fn recovery_code() -> String {
    format!("{}-{}", str::random(10), str::random(10))
}

/// Returns the time step the code matched, or `None` when the code is wrong.
pub fn verify(secret: &str, code: &str) -> laravel::Result<Option<u64>> {
    let now = laravel::now().timestamp().as_second().max(0).unsigned_abs();

    Ok(totp(secret, "")?.check(code.trim(), now))
}

pub fn otpauth_url(secret: &str, account: &str) -> laravel::Result<String> {
    Ok(totp(secret, account)?.to_url()?)
}

pub fn qr_code_svg(url: &str) -> laravel::Result<String> {
    let svg = QrCode::new(url)
        .map_err(|error| laravel::Error::msg(format!("Could not encode the QR code: {error}")))?
        .render::<svg::Color<'_>>()
        .min_dimensions(192, 192)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build();

    Ok(svg)
}

fn totp(secret: &str, account: &str) -> laravel::Result<Totp> {
    let issuer = laravel::config().app.name.replace(':', "");

    let totp = Builder::new()
        .with_secret(Secret::try_from_base32(secret)?)
        .with_issuer(Some(issuer))
        .with_account_name(account.replace(':', ""))
        .build()?;

    Ok(totp)
}
