from fastapi import FastAPI
from prometheus_client import Counter, Histogram, generate_latest
import time

# Metrics
REQUEST_COUNT = Counter('llm_requests_total', 'Total LLM requests', ['method', 'endpoint'])
REQUEST_DURATION = Histogram('llm_request_duration_seconds', 'LLM request duration')
INFERENCE_DURATION = Histogram('llm_inference_duration_seconds', 'LLM inference duration')
ERROR_COUNT = Counter('llm_errors_total', 'Total LLM errors', ['error_type'])

def setup_metrics(app: FastAPI):
    """Setup Prometheus metrics for the LLM service"""
    
    @app.middleware("http")
    async def metrics_middleware(request, call_next):
        start_time = time.time()
        
        response = await call_next(request)
        
        duration = time.time() - start_time
        REQUEST_DURATION.observe(duration)
        REQUEST_COUNT.labels(
            method=request.method,
            endpoint=request.url.path
        ).inc()
        
        return response
    
    @app.get("/metrics")
    async def metrics():
        """Prometheus metrics endpoint"""
        from fastapi.responses import Response
        return Response(generate_latest(), media_type="text/plain")
