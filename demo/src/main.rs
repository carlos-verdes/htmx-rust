mod home;

use std::error::Error;

use home::{Home, HomeUrl};
use htmx_rust::UrlRoutes;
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
    let app = UrlRoutes::new()
        .route_get_to::<HomeUrl>()
        .router()?
        .with_state(clinic);
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
