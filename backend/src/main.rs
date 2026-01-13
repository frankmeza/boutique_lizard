use salvo::prelude::*;

mod db;
mod error;
mod schema;
mod users;

use db::{create_pool, DbPool};
use users::handlers;

#[handler]
async fn health_check() -> &'static str {
    "OK COOL"
}

struct InjectPool(DbPool);

#[handler]
impl InjectPool {
    async fn handle(
        &self,
        req: &mut Request,
        depot: &mut Depot,
        res: &mut Response,
        ctrl: &mut FlowCtrl,
    ) {
        depot.inject(self.0.clone());
        ctrl.call_next(req, depot, res).await;
    }
}

fn create_router(pool: DbPool) -> Router {
    Router::new()
        .hoop(InjectPool(pool))
        .push(Router::with_path("health").get(health_check))
        .push(
            Router::with_path("api/v1")
                .push(
                    Router::with_path("users")
                        .get(handlers::list_users)
                        .post(handlers::create_user)
                )
                .push(
                    Router::with_path("users/{id}")
                        .get(handlers::get_user)
                        .put(handlers::update_user)
                        .delete(handlers::delete_user)
                )
        )
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let pool = create_pool();
    let router = create_router(pool);

    let acceptor = TcpListener::new("127.0.0.1:8080").bind().await;
    println!("Server running at http://127.0.0.1:8080");
    Server::new(acceptor).serve(router).await;
}
