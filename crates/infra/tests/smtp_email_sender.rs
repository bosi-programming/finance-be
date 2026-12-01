use application::EmailSender;
use infra::{SmtpConfig, SmtpEmailSender, SmtpSecurity};
use serde_json::Value;
use testcontainers_modules::testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use testcontainers_modules::testcontainers::{GenericImage, ImageExt};

#[tokio::test]
async fn sending_delivers_one_message_with_the_confirm_link() {
    let mailpit = GenericImage::new("axllent/mailpit", "v1.27")
        .with_exposed_port(1025.tcp())
        .with_exposed_port(8025.tcp())
        .with_wait_for(WaitFor::message_on_stdout("accessible via"))
        .with_env_var("MP_SMTP_AUTH_ACCEPT_ANY", "1")
        .with_env_var("MP_SMTP_AUTH_ALLOW_INSECURE", "1")
        .start()
        .await
        .expect("mailpit container");
    let smtp_port = mailpit.get_host_port_ipv4(1025).await.expect("smtp port");
    let api_port = mailpit.get_host_port_ipv4(8025).await.expect("api port");

    let sender = SmtpEmailSender::new(SmtpConfig {
        host: "127.0.0.1".to_owned(),
        port: smtp_port,
        security: SmtpSecurity::None,
        username: "contato@felipebosi.com".to_owned(),
        password: "secret".to_owned(),
        from: "Finance <contato@felipebosi.com>".to_owned(),
        confirm_url: "https://finance-api.felipebosi.com/accounts/confirm".to_owned(),
    })
    .expect("sender");

    sender
        .send_confirmation("ana@example.com", "tok-123")
        .await
        .expect("send");

    let api = format!("http://127.0.0.1:{api_port}/api/v1");
    let list: Value = reqwest::get(format!("{api}/messages"))
        .await
        .expect("list")
        .json()
        .await
        .expect("list json");
    assert_eq!(list["total"], 1);
    let message = &list["messages"][0];
    assert_eq!(message["To"][0]["Address"], "ana@example.com");
    assert_eq!(message["From"]["Address"], "contato@felipebosi.com");

    let id = message["ID"].as_str().expect("id");
    let full: Value = reqwest::get(format!("{api}/message/{id}"))
        .await
        .expect("message")
        .json()
        .await
        .expect("message json");
    let text = full["Text"].as_str().expect("text");
    assert!(
        text.contains("https://finance-api.felipebosi.com/accounts/confirm?token=tok-123"),
        "{text}"
    );
}
