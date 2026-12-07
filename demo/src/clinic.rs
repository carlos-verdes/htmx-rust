use crate::{
    doctor::Doctor,
    doctors::DoctorsFound,
    home::Home,
    page_number::PageNumber,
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
        Self::with_doctors("Seaside Clinic", &DOCTORS_OF_SEASIDE)
    }

    pub fn with_doctors(name: &'static str, doctors: &'static [Doctor]) -> Self {
        Self { name, doctors }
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
        page: PageNumber,
    ) -> DoctorsFound {
        let mut from_this_page_on = self
            .doctors
            .iter()
            .filter(|doctor| specialty.is_none_or(|specialty| doctor.specialty == specialty))
            .skip(page.pages_before().saturating_mul(DOCTORS_ON_A_PAGE));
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
    Doctor::new(1, "Amal Haddad", Cardiology),
    Doctor::new(2, "Bruno Costa", Dermatology),
    Doctor::new(3, "Chen Wei", Paediatrics),
    Doctor::new(4, "Dana Novak", Cardiology),
    Doctor::new(5, "Elif Kaya", Dermatology),
    Doctor::new(6, "Farah Khan", Cardiology),
    Doctor::new(7, "Goran Petrov", Dermatology),
    Doctor::new(8, "Hana Sato", Cardiology),
];
