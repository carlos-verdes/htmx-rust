use htmx_rust::{UrlParameter, UrlParameterText};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Specialty {
    Cardiology,
    Dermatology,
    Paediatrics,
}

impl Specialty {
    pub const ALL: [Self; 3] = [Self::Cardiology, Self::Dermatology, Self::Paediatrics];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cardiology => "Cardiology",
            Self::Dermatology => "Dermatology",
            Self::Paediatrics => "Paediatrics",
        }
    }

    fn text_in_a_url(self) -> &'static str {
        match self {
            Self::Cardiology => "cardiology",
            Self::Dermatology => "dermatology",
            Self::Paediatrics => "paediatrics",
        }
    }
}

impl UrlParameter for Specialty {
    fn from_url_text(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|specialty| specialty.text_in_a_url() == text)
    }

    fn url_text(&self) -> UrlParameterText<'_> {
        self.text_in_a_url().into()
    }
}
