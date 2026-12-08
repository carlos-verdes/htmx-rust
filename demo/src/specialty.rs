use std::fmt::Display;

use htmx_rust::{Related, Relation, Url, UrlParameter};

use crate::doctors::{self, DoctorsSearch, DoctorsUrl};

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

impl Related for Specialty {
    fn get_related_url(&self, relation: Relation) -> Option<Url> {
        match relation {
            doctors::DOCTORS => {
                Some(DoctorsUrl::of(DoctorsSearch::first_page_of(Some(*self))).into())
            }
            _ => None,
        }
    }
}

impl UrlParameter for Specialty {
    fn from_url_text(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|specialty| specialty.text_in_a_url() == text)
    }

    fn url_text(&self) -> impl Display {
        self.text_in_a_url()
    }
}
