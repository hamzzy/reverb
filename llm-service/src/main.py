from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from contextlib import asynccontextmanager
import uvicorn
import logging

from .inference.engine import InferenceEngine
from .api.routes import router
from .config import Settings
from .monitoring.metrics import setup_metrics

# Configure logging
logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

settings = Settings()

@asynccontextmanager
async def lifespan(app: FastAPI):
    """Application lifespan manager"""
    # Startup: Load model
    logger.info("Starting LLM Service...")
    app.state.inference_engine = InferenceEngine(
        model_path=settings.model_path,
        gpu_memory_utilization=settings.gpu_memory_utilization,
        max_batch_size=settings.max_batch_size,
    )
    await app.state.inference_engine.load_model()
    logger.info("LLM Service ready")
    
    yield
    
    # Shutdown: Cleanup
    logger.info("Shutting down LLM Service...")
    await app.state.inference_engine.shutdown()
    logger.info("LLM Service shutdown complete")

app = FastAPI(
    title="Agentic Search LLM Service",
    version="1.0.0",
    description="LLM service for query rewriting and result evaluation",
    lifespan=lifespan,
)

# Middleware
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_methods=["*"],
    allow_headers=["*"],
)

# Routes
app.include_router(router, prefix="/api/v1")

# Metrics endpoint
setup_metrics(app)

if __name__ == "__main__":
    uvicorn.run(
        "main:app",
        host="0.0.0.0",
        port=8000,
        workers=1,  # Single worker for GPU
        log_level="info",
        reload=False,
    )
