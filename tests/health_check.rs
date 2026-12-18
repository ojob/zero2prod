//! Test the health check.

use zero2prod::run;

#[tokio::test]
async fn health_check_works() {
    let port = spawn_app();
    let client = reqwest::Client::new();

    let resp = client
        .get(&format!("http://127.0.0.1:{port}/health_check"))
        .send()
        .await
        .expect("failed to execute request");

    assert!(resp.status().is_success());
    assert_eq!(Some(0), resp.content_length());
}


/// Launch the app in the background
fn spawn_app() -> String {
    let port: String = "8041".into();
    let server = run("127.0.0.1", &port).expect("failed to spawn server");
    let _ = tokio::spawn(server);
    port
}
