use image::Luma;
use qrcode::QrCode;
use std::io::Cursor;

pub struct SepaPayment<'a> {
    pub bic: &'a str,
    pub beneficiary: &'a str,
    pub iban: &'a str,
    pub amount: f64,
    pub purpose: &'a str,
    pub reference: &'a str,
}

pub fn generate_sepa_qr(payment: SepaPayment<'_>) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let payload = format!(
        "BCD\n002\n1\nSCT\n{}\n{}\n{}\nEUR{:.2}\n{}\n{}\n",
        payment.bic,
        payment.beneficiary,
        payment.iban,
        payment.amount,
        payment.purpose,
        payment.reference
    );
    let code = QrCode::new(payload.as_bytes())?;
    let image = code.render::<Luma<u8>>().build();

    let mut bytes = Vec::new();
    image.write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)?;
    Ok(bytes)
}
