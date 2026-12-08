use crate::support::{httpbin_url, record_test};
use openapi::models::operations;
use openapi::SDK;

#[tokio::test]
async fn auth_basic_auth() {
    record_test("auth-basic-auth");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let res = sdk
        .auth()
        .basic_auth(
            operations::BasicAuthRequest::new("testPass", "testUser"),
            operations::BasicAuthSecurity::new("testPass", "testUser"),
        )
        .send()
        .await
        .unwrap();
    assert!(res.authenticated);
    assert_eq!(res.user, "testUser");
}

#[tokio::test]
async fn auth_no_auth() {
    record_test("auth-no-auth");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    sdk.auth().no_auth().send().await.unwrap();
}
