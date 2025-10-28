# Makefile

.PHONY: help setup test build deploy clean

help: ## Show this help message
	@echo 'Usage: make [target]'
	@echo ''
	@echo 'Available targets:'
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {printf "  %-20s %s\n", $1, $2}' $(MAKEFILE_LIST)

setup: ## Setup development environment
	./scripts/setup_dev_environment.sh

# Building
build-rust: ## Build Rust services
	cd api-gateway && cargo build --release
	cd orchestrator && cargo build --release

build-python: ## Build Python service
	cd llm-service && docker build -t agentic-search/llm-service:latest .

build-all: build-rust build-python ## Build all services

# Testing
test-rust: ## Run Rust tests
	cd api-gateway && cargo test
	cd orchestrator && cargo test

test-python: ## Run Python tests
	cd llm-service && pytest tests/ -v --cov=src

test-integration: ## Run integration tests
	docker-compose -f docker-compose.test.yml up --abort-on-container-exit

test-all: test-rust test-python test-integration ## Run all tests

# Code quality
lint-rust: ## Lint Rust code
	cd api-gateway && cargo clippy -- -D warnings
	cd orchestrator && cargo clippy -- -D warnings

lint-python: ## Lint Python code
	cd llm-service && ruff check src/
	cd llm-service && black --check src/
	cd llm-service && mypy src/

format-rust: ## Format Rust code
	cd api-gateway && cargo fmt
	cd orchestrator && cargo fmt

format-python: ## Format Python code
	cd llm-service && black src/
	cd llm-service && isort src/

lint-all: lint-rust lint-python ## Run all linters
format-all: format-rust format-python ## Format all code

# Development
dev-up: ## Start development environment
	docker-compose up -d

dev-down: ## Stop development environment
	docker-compose down

dev-logs: ## Show development logs
	docker-compose logs -f

watch-rust: ## Watch and rebuild Rust services
	cd api-gateway && cargo watch -x run

watch-python: ## Watch and reload Python service
	cd llm-service && uvicorn src.main:app --reload

# Benchmarking
benchmark-rust: ## Benchmark Rust services
	cd api-gateway && cargo bench
	cd orchestrator && cargo bench

benchmark-load: ## Run load tests
	locust -f tests/load/locustfile.py --headless -u 100 -r 10 -t 5m

benchmark-all: benchmark-rust benchmark-load ## Run all benchmarks

# Deployment
deploy-dev: ## Deploy to dev environment
	kubectl apply -k k8s/overlays/dev/

deploy-staging: ## Deploy to staging environment
	kubectl apply -k k8s/overlays/staging/

deploy-prod: ## Deploy to production environment
	kubectl apply -k k8s/overlays/production/

# Model management
download-model: ## Download pre-trained model
	python scripts/download_model.py --model-name meta-llama/Llama-2-8b-hf

finetune-model: ## Fine-tune model
	python scripts/finetune_model.py --data-path training_data.jsonl

evaluate-model: ## Evaluate model performance
	python scripts/evaluate_model.py --model-path ./models/llama-8b-search-final

# Documentation
docs-serve: ## Serve documentation locally
	mkdocs serve

docs-build: ## Build documentation
	mkdocs build

# Cleanup
clean-rust: ## Clean Rust build artifacts
	cd api-gateway && cargo clean
	cd orchestrator && cargo clean

clean-python: ## Clean Python artifacts
	find . -type d -name "__pycache__" -exec rm -rf {} +
	find . -type f -name "*.pyc" -delete

clean-docker: ## Clean Docker resources
	docker-compose down -v
	docker system prune -f

clean-all: clean-rust clean-python clean-docker ## Clean all artifacts
