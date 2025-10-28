from pydantic import BaseModel, Field
from typing import List, Dict, Optional

class RewriteRequest(BaseModel):
    query: str = Field(..., description="Original search query")
    context: Dict = Field(default_factory=dict, description="Search context")
    iteration: int = Field(default=1, ge=1, le=3)
    previous_results: Optional[List[Dict]] = None

class QueryRewrite(BaseModel):
    es_query: Dict = Field(..., description="Elasticsearch query JSON")
    reasoning: str = Field(..., description="Why this rewrite was chosen")
    strategy: str = Field(..., description="Rewrite strategy used")

class RewriteResponse(BaseModel):
    original_query: str
    rewrites: List[QueryRewrite]
    iteration: int

class EvaluationRequest(BaseModel):
    query: str
    results: List[Dict]
    expected_quality_score: float = Field(default=0.8, ge=0.0, le=1.0)

class EvaluationResponse(BaseModel):
    quality_score: float
    should_retry: bool
    issues: List[str]
    suggestions: List[str]
