fn main() {
    println!(
        "{} runtime scaffold ready (target bind: {})",
        ms_core::APP_NAME,
        ms_api::bind_address()
    );
}
