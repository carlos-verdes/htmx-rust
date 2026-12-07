use htmx_rust::{Resource, ResourceUrl, UrlPattern};

use crate::specialty::Specialty;

/// No controller answers it yet: a doctor that does not exist needs an answer that is not `200`.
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

impl Resource for Doctor {
    type CanonicalUrl = DoctorUrl;

    fn canonical_url(&self) -> DoctorUrl {
        DoctorUrl {
            doctor: self.doctor,
        }
    }
}
