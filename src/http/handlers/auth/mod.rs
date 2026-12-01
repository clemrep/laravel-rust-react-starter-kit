pub mod confirmed_password;
pub mod email_verification;
pub mod new_password;
pub mod password_reset_link;
pub mod registration;
pub mod session;
pub mod two_factor_challenge;
pub mod verified_email;

/// Describes the `password` rule's default (at least 8 characters) to password managers.
pub const PASSWORD_RULES: &str = "minlength: 8;";
