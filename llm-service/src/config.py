from pydantic_settings import BaseSettings
from typing import Optional
import os

class Settings(BaseSettings):
    """Application settings"""
    
    # Model configuration
    model_path: str = os.getenv("MODEL_PATH", "/models/llama-8b-search")
    gpu_memory_utilization: float = float(os.getenv("GPU_MEMORY_UTILIZATION", "0.9"))
    max_batch_size: int = int(os.getenv("MAX_BATCH_SIZE", "32"))
    
    # Service configuration
    host: str = "0.0.0.0"
    port: int = 8000
    
    # Redis configuration
    redis_url: str = os.getenv("REDIS_URL", "redis://localhost:6379")
    
    # Logging
    log_level: str = os.getenv("LOG_LEVEL", "INFO")
    
    class Config:
        env_file = ".env"
        case_sensitive = False
