# Contributing to Agentic Search

Thank you for your interest in contributing to the Agentic Search project! This document provides guidelines for contributing to the project.

## Development Setup

### Prerequisites

- Rust 1.75+
- Python 3.11+
- Docker & Docker Compose
- Kubernetes (for production deployment)

### Quick Start

1. **Clone the repository:**
   ```bash
   git clone <repository-url>
   cd agentic-search
   ```

2. **Setup development environment:**
   ```bash
   make setup
   ```

3. **Start development environment:**
   ```bash
   make dev-up
   ```

## Project Structure

```
agentic-search/
├── api-gateway/          # Rust API Gateway service
│   ├── src/
│   │   ├── handlers/     # HTTP request handlers
│   │   ├── middleware/   # Authentication, rate limiting
│   │   └── models/       # Request/response models
│   └── Cargo.toml
├── orchestrator/         # Rust Query Orchestrator
│   ├── src/
│   │   ├── pipeline/     # Query pipeline state machine
│   │   ├── cache/        # Semantic caching
│   │   ├── evaluation/   # Result quality evaluation
│   │   └── clients/      # External service clients
│   └── Cargo.toml
├── llm-service/         # Python LLM service
│   ├── src/
│   │   ├── api/         # FastAPI routes
│   │   ├── inference/   # vLLM integration
│   │   ├── rewriting/   # Query rewriting logic
│   │   └── evaluation/  # Quality scoring
│   └── requirements.txt
├── k8s/                 # Kubernetes configurations
├── monitoring/           # Prometheus, Grafana configs
├── scripts/             # Development scripts
└── docs/                # Documentation
```

## Development Workflow

### Code Style

**Rust:**
- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting
- Follow Rust naming conventions

**Python:**
- Use `black` for formatting
- Use `ruff` for linting
- Use `mypy` for type checking
- Follow PEP 8 conventions

### Testing

Run tests for all components:
```bash
make test-all
```

Run tests for specific components:
```bash
make test-rust      # Rust services
make test-python    # Python service
make test-integration  # Integration tests
```

### Building

Build all services:
```bash
make build-all
```

Build specific services:
```bash
make build-rust     # Rust services
make build-python   # Python service
```

## Architecture Overview

The Agentic Search system consists of three main components:

### 1. API Gateway (Rust)
- Elasticsearch REST API compatibility layer
- Authentication and authorization
- Rate limiting and request validation
- Request/response logging and tracing

### 2. Query Orchestrator (Rust)
- Agentic search loop with adaptive retry logic
- LLM query rewriting with multiple strategies
- Semantic caching with Redis
- Result quality evaluation and fusion

### 3. LLM Service (Python)
- FastAPI service with vLLM/TGI integration
- Query rewriting with prompt templates
- Result quality scoring
- Batch inference optimization

## Key Features

- **Elasticsearch Compatibility**: Drop-in replacement with full REST API support
- **Intelligent Query Rewriting**: LLM-powered query optimization
- **Agentic Search Loop**: Adaptive retry with quality evaluation
- **High Performance**: Sub-200ms p95 latency with caching
- **Enterprise Ready**: Authentication, monitoring, observability
- **Scalable**: Kubernetes-native with auto-scaling

## Performance Targets

- **Latency**: Sub-200ms p95 latency
- **Throughput**: 10,000+ QPS per node
- **Cache Hit Rate**: >70% for repeated queries
- **Availability**: 99.9% uptime

## Monitoring & Observability

The system includes comprehensive monitoring:

- **Prometheus**: Metrics collection
- **Grafana**: Dashboards and visualization
- **Jaeger**: Distributed tracing
- **Custom Metrics**: Query performance, cache hit rates, LLM inference times

## Deployment

### Local Development
```bash
make dev-up
```

### Kubernetes Deployment
```bash
make deploy-prod
```

### Docker Compose
```bash
docker-compose up -d
```

## Model Management

### Download Pre-trained Model
```bash
make download-model
```

### Fine-tune Model
```bash
make finetune-model
```

### Evaluate Model Performance
```bash
make evaluate-model
```

## Contributing Guidelines

1. **Fork the repository** and create a feature branch
2. **Write tests** for new functionality
3. **Ensure all tests pass** with `make test-all`
4. **Follow code style** guidelines
5. **Update documentation** as needed
6. **Submit a pull request** with a clear description

## Code Review Process

1. All code changes require review
2. CI/CD pipeline must pass
3. Tests must have adequate coverage
4. Documentation must be updated
5. Performance impact must be considered

## Issue Reporting

When reporting issues, please include:

- **Environment details** (OS, versions)
- **Steps to reproduce**
- **Expected vs actual behavior**
- **Logs and error messages**
- **Performance metrics** (if applicable)

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Support

- **Documentation**: [docs/](docs/)
- **Issues**: GitHub Issues
- **Discussions**: GitHub Discussions
- **Discord**: [Community Server](https://discord.gg/agentic-search)
