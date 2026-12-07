use std::num::NonZeroU64;

use crate::{
    doctor::Doctor,
    doctors::DoctorsFound,
    home::Home,
    specialty::Specialty::{self, Cardiology, Dermatology, Paediatrics},
};

const DOCTORS_ON_A_PAGE: usize = 3;

#[derive(Clone)]
pub struct Clinic {
    name: &'static str,
    doctors: &'static [Doctor],
}

impl Clinic {
    pub fn seaside() -> Self {
        Self {
            name: "Seaside Clinic",
            doctors: &DOCTORS_OF_SEASIDE,
        }
    }

    pub async fn home(&self) -> Home {
        Home {
            clinic: self.name,
            specialties: &Specialty::ALL,
        }
    }

    pub async fn find_doctors(
        &self,
        specialty: Option<Specialty>,
        page: NonZeroU64,
    ) -> DoctorsFound {
        let pages_before = usize::try_from(page.get().saturating_sub(1)).unwrap_or(usize::MAX);
        let mut from_this_page_on = self
            .doctors
            .iter()
            .filter(|doctor| specialty.is_none_or(|specialty| doctor.specialty == specialty))
            .skip(pages_before.saturating_mul(DOCTORS_ON_A_PAGE));
        let doctors = from_this_page_on
            .by_ref()
            .take(DOCTORS_ON_A_PAGE)
            .copied()
            .collect();
        DoctorsFound {
            specialty,
            page,
            doctors,
            more_follow: from_this_page_on.next().is_some(),
        }
    }
}

const DOCTORS_OF_SEASIDE: [Doctor; 8] = [
    doctor(1, "Amal Haddad", Cardiology),
    doctor(2, "Bruno Costa", Dermatology),
    doctor(3, "Chen Wei", Paediatrics),
    doctor(4, "Dana Novak", Cardiology),
    doctor(5, "Elif Kaya", Paediatrics),
    doctor(6, "Farah Khan", Cardiology),
    doctor(7, "Goran Petrov", Dermatology),
    doctor(8, "Hana Sato", Cardiology),
];

const fn doctor(doctor: u64, name: &'static str, specialty: Specialty) -> Doctor {
    Doctor {
        doctor,
        name,
        specialty,
    }
}
