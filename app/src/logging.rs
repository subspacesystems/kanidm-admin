const DEFAULT_FILTER: &str = "info,tracing::span=warn,swc_ecma_codegen=off";

pub fn init() {
    env_logger::Builder::from_env(env_logger::Env::new().default_filter_or(DEFAULT_FILTER)).init();
}
