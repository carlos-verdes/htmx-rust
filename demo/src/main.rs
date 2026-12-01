#![cfg_attr(
    not(test),
    forbid(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::indexing_slicing,
        clippy::string_slice,
        clippy::arithmetic_side_effects,
        clippy::disallowed_macros,
        clippy::disallowed_methods
    )
)]

mod home;

use std::error::Error;

use home::{Home, HomeUrl};
use htmx_rust::Urls;
use tokio::{net::TcpListener, runtime::Runtime};

#[derive(Clone)]
pub struct Clinic {
    name: &'static str,
}

impl Clinic {
    pub async fn home(&self) -> Home {
        Home { clinic: self.name }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    Runtime::new()?.block_on(serve(Clinic {
        name: "Seaside Clinic",
    }))
}

async fn serve(clinic: Clinic) -> Result<(), Box<dyn Error>> {
    let app = Urls::new().get::<HomeUrl>().router()?.with_state(clinic);
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
