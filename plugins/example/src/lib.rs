//! Shows how a plugin of the admin is made: a menu, a screen, and data from `apis/api`.
//!
//! Delete it with the first real one: this directory, and `example` in the `Cargo.toml` and
//! `src/main.rs` of `apps/admin`.

mod routes;

yeollin_plugin::yeollin_plugin! {
    name: "example",
    author: "DevFive",
    title: "Service status",
    title_ko: "서비스 상태",
    description: "Shows whether the service and its database answer.",
    description_ko: "서비스와 데이터베이스가 응답하는지 보여 줍니다.",
}
