use htmx_rust::{Related, Resource, ResourceUrl, UrlPattern};

use crate::specialty::Specialty;

pub struct DoctorUrl {
    doctor: u64,
}

impl ResourceUrl for DoctorUrl {
    type Parameters = (u64,);

    const URL_PATTERN: UrlPattern<Self::Parameters> =
        UrlPattern::ROOT.segment("doctors").parameter::<u64>();

    fn from_parameters((doctor,): Self::Parameters) -> Self {
        Self { doctor }
    }

    fn parameters(&self) -> (&u64,) {
        (&self.doctor,)
    }
}

#[derive(Clone, Copy)]
pub struct Doctor {
    pub doctor: u64,
    pub name: &'static str,
    pub specialty: Specialty,
}

impl Doctor {
    pub const fn new(doctor: u64, name: &'static str, specialty: Specialty) -> Self {
        Self {
            doctor,
            name,
            specialty,
        }
    }
}

impl Related for Doctor {}

impl Resource for Doctor {
    type CanonicalUrl = DoctorUrl;

    fn canonical_url(&self) -> DoctorUrl {
        DoctorUrl {
            doctor: self.doctor,
        }
    }
}
