from fastapi import APIRouter, HTTPException, Request
from .models import (
    RewriteRequest,
    RewriteResponse,
    EvaluationRequest,
    EvaluationResponse,
)
from ..rewriting.query_rewriter import QueryRewriter
from ..evaluation.quality_scorer import QualityScorer

router = APIRouter()

@router.post("/rewrite", response_model=RewriteResponse)
async def rewrite_query(request: RewriteRequest, app_request: Request):
    """Rewrite query for better search results"""
    try:
        engine = app_request.app.state.inference_engine
        rewriter = QueryRewriter(engine)
        
        rewrites = await rewriter.rewrite(
            original_query=request.query,
            context=request.context,
            iteration=request.iteration,
            previous_results=request.previous_results,
        )
        
        return RewriteResponse(
            original_query=request.query,
            rewrites=rewrites,
            iteration=request.iteration,
        )
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))

@router.post("/evaluate", response_model=EvaluationResponse)
async def evaluate_results(request: EvaluationRequest, app_request: Request):
    """Evaluate search result quality"""
    try:
        engine = app_request.app.state.inference_engine
        scorer = QualityScorer(engine)
        
        evaluation = await scorer.score_results(
            query=request.query,
            results=request.results,
            expected_score=request.expected_quality_score,
        )
        
        return EvaluationResponse(**evaluation)
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))

@router.get("/health")
async def health_check(app_request: Request):
    """Health check endpoint"""
    engine = app_request.app.state.inference_engine
    
    return {
        "status": "healthy" if engine.llm else "initializing",
        "model": engine.model_path,
    }

@router.get("/metrics")
async def metrics():
    """Prometheus metrics endpoint"""
    from prometheus_client import generate_latest
    from fastapi.responses import Response
    return Response(generate_latest(), media_type="text/plain")
