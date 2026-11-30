use askama::Template;
use chrono::NaiveDate;
use resend_rs::{
    Resend,
    types::{CreateAttachment, CreateEmailBaseOptions},
};

pub trait EmailContent: Template {
    fn subject(&self) -> String;
    fn recipients(&self) -> Vec<String>;
    fn attachments(&self) -> Vec<CreateAttachment> {
        Vec::new()
    }
}

impl EmailContent for OwnerNotificationEmail<'_> {
    fn subject(&self) -> String {
        format!("Rezervacija od {}", &self.guest_name)
    }
    fn recipients(&self) -> Vec<String> {
        vec!["valentin.vareskic@gmail.com".to_string()]
    }
}

#[derive(Debug, Template)]
#[template(path = "owner_notification.html")]
pub struct OwnerNotificationEmail<'a> {
    pub guest_name: &'a str,
    pub start_date: &'a str,
    pub end_date: &'a str,
    pub total_price: u32,
    pub guests: u8,
}

impl EmailContent for ReservationConfirmationEmail<'_> {
    fn subject(&self) -> String {
        match self.language {
            "en" => format!("Reservation Confirmation - Villa Prgić"),
            "de" => format!("Reservierungsbestätigung - Villa Prgić"),
            "hr" => format!("Potvrda rezervacije - Villa Prgić"),
            _ => format!("Reservation Confirmation - Villa Prgić"),
        }
    }
    fn recipients(&self) -> Vec<String> {
        vec![self.guest_email.to_string()]
    }

    fn attachments(&self) -> Vec<CreateAttachment> {
        vec![
            CreateAttachment::from_content(self.qr_bytes.clone())
                .with_filename("payment-qr.png")
                .with_content_id("qr-code"),
        ]
    }
}

#[derive(Debug, Template)]
#[template(path = "confirmation_mail.html")]
pub struct ReservationConfirmationEmail<'a> {
    pub language: &'a str, // "en", "hr", "de"

    pub guest_name: &'a str,
    pub guest_email: &'a str,
    pub apartment_number: &'a i64,

    pub start_date: &'a NaiveDate,
    pub end_date: &'a NaiveDate,

    pub bedrooms: u8,
    pub double_beds: u8,
    pub guests: u8,

    pub nightly_price: &'a u16,
    pub total_price: &'a u32,
    pub deposit_amount: &'a u32,
    pub remaining_amount: &'a u32,

    pub qr_bytes: Vec<u8>,
}

pub async fn send_email<T: EmailContent>(
    client: &Resend,
    email_content: T,
) -> Result<(), Box<dyn std::error::Error>> {
    tracing::info!("Sending email");
    let from = "info@apartmani-prgic.hr";
    let html = email_content.render()?;

    let email =
        CreateEmailBaseOptions::new(from, email_content.recipients(), email_content.subject())
            .with_html(&html)
            .with_attachments(email_content.attachments());

    if let Err(error) = client.emails.send(email).await {
        tracing::error!(error = ?error, "Unable to send email");
    }
    Ok(())
}
