use tokio;
use tracing;

mod pipeline;
mod cache;
mod evaluation;
mod fusion;
mod clients;
mod telemetry;
mod config;

use config::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .json()
        .init();

    // Load configuration
    let config = Config::from_env()?;

    tracing::info!("Query Orchestrator starting...");

    // Initialize clients
    let llm_client = clients::llm::LLMClient::new(config.llm_service_url.clone());
    let es_client = clients::elasticsearch::ESClient::new(config.elasticsearch_url.clone());
    let redis_client = clients::redis::RedisClient::new(config.redis_url.clone());

    // Initialize pipeline components
    let pipeline = pipeline::state_machine::QueryPipeline::new(
        llm_client,
        es_client,
        redis_client,
        config,
    );

    tracing::info!("Query Orchestrator ready");

    // Start the orchestrator service
    pipeline.run().await?;

    Ok(())
}