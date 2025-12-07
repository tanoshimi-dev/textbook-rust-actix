use lettre::{
    message::header::ContentType,
    transport::smtp::authentication::Credentials,
    Message, SmtpTransport, Transport,
};
use std::env;

#[derive(Clone)]
pub struct EmailService {
    smtp_host: String,
    smtp_port: u16,
    from_email: String,
}

impl EmailService {
    pub fn new() -> Self {
        Self {
            smtp_host: env::var("SMTP_HOST").unwrap_or_else(|_| "localhost".to_string()),
            smtp_port: env::var("SMTP_PORT")
                .unwrap_or_else(|_| "1025".to_string())
                .parse()
                .unwrap_or(1025),
            from_email: env::var("FROM_EMAIL")
                .unwrap_or_else(|_| "noreply@actix-store.com".to_string()),
        }
    }

    pub async fn send_welcome_email(&self, to_email: &str, username: &str) -> Result<(), String> {
        let email = Message::builder()
            .from(self.from_email.parse().map_err(|e| format!("Invalid from email: {}", e))?)
            .to(to_email.parse().map_err(|e| format!("Invalid to email: {}", e))?)
            .subject("Welcome to Actix Store!")
            .header(ContentType::TEXT_HTML)
            .body(format!(
                r#"
                <html>
                    <body>
                        <h1>Welcome, {}!</h1>
                        <p>Thank you for registering at Actix Store.</p>
                        <p>We're excited to have you on board!</p>
                        <br>
                        <p>Best regards,<br>The Actix Store Team</p>
                    </body>
                </html>
                "#,
                username
            ))
            .map_err(|e| format!("Failed to build email: {}", e))?;

        let mailer = SmtpTransport::builder_dangerous(&self.smtp_host)
            .port(self.smtp_port)
            .build();

        mailer
            .send(&email)
            .map_err(|e| format!("Failed to send email: {}", e))?;

        log::info!("Welcome email sent to {}", to_email);
        Ok(())
    }

    pub async fn send_order_confirmation(
        &self,
        to_email: &str,
        order_id: &str,
        total: f64,
    ) -> Result<(), String> {
        let email = Message::builder()
            .from(self.from_email.parse().map_err(|e| format!("Invalid from email: {}", e))?)
            .to(to_email.parse().map_err(|e| format!("Invalid to email: {}", e))?)
            .subject("Order Confirmation")
            .header(ContentType::TEXT_HTML)
            .body(format!(
                r#"
                <html>
                    <body>
                        <h1>Order Confirmation</h1>
                        <p>Your order has been confirmed!</p>
                        <p><strong>Order ID:</strong> {}</p>
                        <p><strong>Total:</strong> ${:.2}</p>
                        <br>
                        <p>Thank you for your purchase!</p>
                        <p>Best regards,<br>The Actix Store Team</p>
                    </body>
                </html>
                "#,
                order_id, total
            ))
            .map_err(|e| format!("Failed to build email: {}", e))?;

        let mailer = SmtpTransport::builder_dangerous(&self.smtp_host)
            .port(self.smtp_port)
            .build();

        mailer
            .send(&email)
            .map_err(|e| format!("Failed to send email: {}", e))?;

        log::info!("Order confirmation email sent to {}", to_email);
        Ok(())
    }
}
