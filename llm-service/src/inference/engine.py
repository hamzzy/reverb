from vllm import LLM, SamplingParams
from typing import List, Dict
import asyncio
from concurrent.futures import ThreadPoolExecutor
import logging

logger = logging.getLogger(__name__)

class InferenceEngine:
    def __init__(
        self,
        model_path: str,
        gpu_memory_utilization: float = 0.9,
        max_batch_size: int = 32,
    ):
        self.model_path = model_path
        self.gpu_memory_utilization = gpu_memory_utilization
        self.max_batch_size = max_batch_size
        self.llm = None
        self.executor = ThreadPoolExecutor(max_workers=4)
        
    async def load_model(self):
        """Load model on startup"""
        logger.info(f"Loading model from {self.model_path}")
        loop = asyncio.get_event_loop()
        self.llm = await loop.run_in_executor(
            self.executor,
            lambda: LLM(
                model=self.model_path,
                gpu_memory_utilization=self.gpu_memory_utilization,
                max_model_len=4096,
                tensor_parallel_size=1,  # Adjust for multi-GPU
            )
        )
        logger.info("Model loaded successfully")
        
    async def generate(
        self,
        prompts: List[str],
        max_tokens: int = 512,
        temperature: float = 0.7,
    ) -> List[str]:
        """Generate completions for prompts"""
        sampling_params = SamplingParams(
            temperature=temperature,
            top_p=0.9,
            max_tokens=max_tokens,
        )
        
        loop = asyncio.get_event_loop()
        outputs = await loop.run_in_executor(
            self.executor,
            lambda: self.llm.generate(prompts, sampling_params)
        )
        
        return [output.outputs[0].text for output in outputs]
    
    async def shutdown(self):
        """Cleanup resources"""
        logger.info("Shutting down inference engine")
        self.executor.shutdown(wait=True)
        logger.info("Inference engine shutdown complete")
