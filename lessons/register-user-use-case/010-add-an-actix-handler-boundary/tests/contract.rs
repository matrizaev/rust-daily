use actix_web::{test, web, App};
use rust_daily_lesson::{adapters::register_user_handler, infrastructure::InMemoryUserRepository};
#[actix_rt::test]
async fn accepts_json() {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(InMemoryUserRepository::new()))
            .route(
                "/register",
                web::post().to(register_user_handler::<InMemoryUserRepository>),
            ),
    )
    .await;
    for status in [201, 409] {
        let req = test::TestRequest::post()
            .uri("/register")
            .set_json(serde_json::json!({"email":"a@b","display_name":"A"}))
            .to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status().as_u16(), status);
        let expected: &[u8] = if status == 201 {
            b"1"
        } else {
            b"registration failed"
        };
        assert_eq!(test::read_body(res).await.as_ref(), expected);
    }
}
