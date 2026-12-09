use crate::support::{httpbin_url, record_test};
use openapi::models::operations;
use openapi::Sdk;

#[tokio::test]
async fn auth_basic_auth() {
    record_test("auth-basic-auth");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let res = sdk
        .auth()
        .basic_auth(
            operations::BasicAuthRequest::new(operations::BasicAuthRequestParams {
                user: "testUser".into(),
                passwd: "testPass".into(),
            }),
            operations::BasicAuthSecurity::new(operations::BasicAuthSecurityParams {
                username: "testUser".into(),
                password: "testPass".into(),
            }),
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

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    sdk.auth().no_auth().send().await.unwrap();
}
