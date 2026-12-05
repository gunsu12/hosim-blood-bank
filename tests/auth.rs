use app::http::handlers::{dashboard, sessions};
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_view_the_login_page(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        password: "password",
    })
    .await?;

    let response = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "true"),
        ])
        .await;

    response
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("user.email", &user.email)
        .missing("user.password");

    Ok(())
}

#[laravel::test]
async fn users_cannot_log_in_with_invalid_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        password: "password",
    })
    .await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_rate_limited(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        password: "password",
    })
    .await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_too_many_requests()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_are_redirected_from_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_from_dashboard_to_login(app: Application) -> laravel::Result<()> {
    app.get("/dashboard")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Register");

    app.post("/register")
        .form([
            ("name", "Siti Rahma"),
            ("email", "Siti@Example.COM"),
            ("password", "rahasia123"),
            ("password_confirmation", "rahasia123"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({
            "email": "siti@example.com",
            "name": "Siti Rahma",
        }),
    )
    .await;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Siti Lain"),
            ("email", "siti@example.com"),
            ("password", "rahasia123"),
            ("password_confirmation", "rahasia123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_guest();

    Ok(())
}
