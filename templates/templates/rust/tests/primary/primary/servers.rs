use crate::support::{httpbin_url, record_test, serve, request_line, Canned};
use openapi::Sdk;

#[tokio::test]
async fn servers_select_global_server_valid() {
    record_test("servers-select-global-server-valid");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    sdk.servers().select_global_server().send().await.unwrap();
}

#[tokio::test]
async fn servers_override_global_server_url() {
    record_test("servers-override-global-server-url");

    let (base, log) = serve(vec![Canned::json(200, "{}")]).await;
    let sdk = Sdk::builder().build().unwrap();

    sdk.servers()
        .servers_override_global_server_url()
        .server_url(format!("{base}/anything"))
        .send()
        .await
        .unwrap();
    assert_eq!(request_line(&log.lock().unwrap()[0]), "GET /anything/ping HTTP/1.1");
}

#[tokio::test]
async fn servers_override_operation_server_url() {
    record_test("servers-override-operation-server-url");

    let (base, log) = serve(vec![Canned::json(200, "{}")]).await;
    let sdk = Sdk::builder().build().unwrap();

    sdk.servers()
        .servers_override_operation_server_url()
        .server_url(format!("{base}/anything"))
        .send()
        .await
        .unwrap();
    assert_eq!(request_line(&log.lock().unwrap()[0]), "GET /anything/ping HTTP/1.1");
}
