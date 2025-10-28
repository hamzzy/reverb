# Agentic Search - Deployment Guide

## Overview

This guide covers deploying the Agentic Search system in various environments, from local development to production Kubernetes clusters.

## Prerequisites

### Local Development
- Docker & Docker Compose
- Rust 1.75+
- Python 3.11+
- NVIDIA GPU (for LLM service)

### Production Deployment
- Kubernetes cluster (1.24+)
- NVIDIA GPU nodes
- Persistent storage
- Load balancer
- DNS configuration

## Local Development Deployment

### Quick Start
```bash
# Clone repository
git clone <repository-url>
cd agentic-search

# Setup environment
make setup

# Start all services
make dev-up
```

### Manual Setup
```bash
# Start infrastructure services
docker-compose up -d elasticsearch redis prometheus grafana

# Build and start application services
docker-compose up -d api-gateway orchestrator llm-service
```

### Verify Deployment
```bash
# Check API Gateway
curl http://localhost:9200/health

# Check LLM Service
curl http://localhost:8000/api/v1/health

# Check Elasticsearch
curl http://localhost:9201/_cluster/health
```

## Kubernetes Deployment

### Prerequisites

1. **Kubernetes Cluster**: Version 1.24 or higher
2. **GPU Nodes**: NVIDIA GPU support with device plugin
3. **Storage**: Persistent volume support
4. **Ingress**: Load balancer or ingress controller
5. **DNS**: Domain name configuration

### Cluster Setup

#### Install NVIDIA Device Plugin
```bash
kubectl apply -f https://raw.githubusercontent.com/NVIDIA/k8s-device-plugin/v0.14.1/nvidia-device-plugin.yml
```

#### Create Storage Classes
```yaml
apiVersion: storage.k8s.io/v1
kind: StorageClass
metadata:
  name: fast-ssd
provisioner: kubernetes.io/gce-pd
parameters:
  type: pd-ssd
  replication-type: regional-pd
```

### Deploy Base Components
```bash
# Apply base configuration
kubectl apply -k k8s/base/

# Verify namespace creation
kubectl get namespace agentic-search
```

### Deploy Services

#### 1. Deploy Infrastructure
```bash
# Deploy Redis cluster
kubectl apply -f k8s/redis/statefulset.yaml

# Deploy Elasticsearch
kubectl apply -f k8s/elasticsearch/statefulset.yaml

# Wait for services to be ready
kubectl wait --for=condition=ready pod -l app=redis-cluster -n agentic-search --timeout=300s
kubectl wait --for=condition=ready pod -l app=elasticsearch -n agentic-search --timeout=300s
```

#### 2. Deploy Application Services
```bash
# Deploy LLM Service
kubectl apply -f k8s/llm-service/deployment.yaml

# Deploy Orchestrator
kubectl apply -f k8s/orchestrator/deployment.yaml

# Deploy API Gateway
kubectl apply -f k8s/api-gateway/deployment.yaml

# Wait for deployments
kubectl wait --for=condition=available deployment/llm-service -n agentic-search --timeout=600s
kubectl wait --for=condition=available deployment/orchestrator -n agentic-search --timeout=300s
kubectl wait --for=condition=available deployment/api-gateway -n agentic-search --timeout=300s
```

#### 3. Deploy Monitoring
```bash
# Deploy Prometheus
kubectl apply -f k8s/monitoring/prometheus.yaml

# Deploy Grafana
kubectl apply -f k8s/monitoring/grafana.yaml
```

### Configure Ingress

#### Create Ingress Resource
```yaml
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: agentic-search-ingress
  namespace: agentic-search
  annotations:
    nginx.ingress.kubernetes.io/ssl-redirect: "true"
    nginx.ingress.kubernetes.io/backend-protocol: "HTTP"
spec:
  tls:
  - hosts:
    - search.yourdomain.com
    secretName: agentic-search-tls
  rules:
  - host: search.yourdomain.com
    http:
      paths:
      - path: /
        pathType: Prefix
        backend:
          service:
            name: api-gateway
            port:
              number: 9200
```

#### Apply Ingress
```bash
kubectl apply -f ingress.yaml
```

### Verify Deployment

#### Check Pod Status
```bash
kubectl get pods -n agentic-search
```

#### Check Services
```bash
kubectl get services -n agentic-search
```

#### Check Ingress
```bash
kubectl get ingress -n agentic-search
```

#### Test API Endpoints
```bash
# Get external IP
EXTERNAL_IP=$(kubectl get ingress agentic-search-ingress -n agentic-search -o jsonpath='{.status.loadBalancer.ingress[0].ip}')

# Test health endpoint
curl https://search.yourdomain.com/health

# Test search endpoint
curl -X POST https://search.yourdomain.com/_search \
  -H "Content-Type: application/json" \
  -d '{"query": {"match_all": {}}}'
```

## Production Configuration

### Resource Requirements

#### API Gateway
- **CPU**: 2 cores per replica
- **Memory**: 2GB per replica
- **Replicas**: 3-20 (auto-scaling)

#### Orchestrator
- **CPU**: 4 cores per replica
- **Memory**: 4GB per replica
- **Replicas**: 2-10 (auto-scaling)

#### LLM Service
- **CPU**: 8 cores per replica
- **Memory**: 32GB per replica
- **GPU**: 1 NVIDIA GPU per replica
- **Replicas**: 2-8 (GPU-bound scaling)

#### Redis Cluster
- **CPU**: 2 cores per node
- **Memory**: 4GB per node
- **Nodes**: 6 (3 masters + 3 replicas)

#### Elasticsearch
- **CPU**: 4 cores per node
- **Memory**: 8GB per node
- **Nodes**: 3-9 (odd number for quorum)

### Security Configuration

#### Network Policies
```yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: agentic-search-netpol
  namespace: agentic-search
spec:
  podSelector: {}
  policyTypes:
  - Ingress
  - Egress
  ingress:
  - from:
    - namespaceSelector:
        matchLabels:
          name: ingress-nginx
    ports:
    - protocol: TCP
      port: 9200
  egress:
  - to:
    - namespaceSelector:
        matchLabels:
          name: agentic-search
    ports:
    - protocol: TCP
      port: 8080
    - protocol: TCP
      port: 8000
    - protocol: TCP
      port: 6379
    - protocol: TCP
      port: 9200
```

#### RBAC Configuration
```yaml
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  namespace: agentic-search
  name: agentic-search-role
rules:
- apiGroups: [""]
  resources: ["pods", "services", "configmaps", "secrets"]
  verbs: ["get", "list", "watch"]
- apiGroups: ["apps"]
  resources: ["deployments", "statefulsets"]
  verbs: ["get", "list", "watch"]
```

### Monitoring Setup

#### Prometheus Configuration
```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: prometheus-config
  namespace: agentic-search
data:
  prometheus.yml: |
    global:
      scrape_interval: 15s
    scrape_configs:
    - job_name: 'agentic-search'
      kubernetes_sd_configs:
      - role: pod
        namespaces:
          names:
          - agentic-search
```

#### Grafana Dashboards
```bash
# Import dashboards
kubectl create configmap grafana-dashboards \
  --from-file=dashboard.json=monitoring/grafana/dashboard.json \
  -n agentic-search
```

### Backup Configuration

#### Elasticsearch Snapshots
```yaml
apiVersion: batch/v1
kind: CronJob
metadata:
  name: es-snapshot
  namespace: agentic-search
spec:
  schedule: "0 2 * * *"  # Daily at 2 AM
  jobTemplate:
    spec:
      template:
        spec:
          containers:
          - name: snapshot
            image: elasticsearch:8.11.0
            command:
            - /bin/bash
            - -c
            - |
              curl -X PUT "elasticsearch:9200/_snapshot/backup/snapshot_$(date +%Y%m%d)" \
                -H 'Content-Type: application/json' \
                -d '{"indices": "*", "ignore_unavailable": true}'
          restartPolicy: OnFailure
```

## Scaling Configuration

### Horizontal Pod Autoscaler
```yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: api-gateway-hpa
  namespace: agentic-search
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: api-gateway
  minReplicas: 3
  maxReplicas: 20
  metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 70
  - type: Resource
    resource:
      name: memory
      target:
        type: Utilization
        averageUtilization: 80
```

### Vertical Pod Autoscaler
```yaml
apiVersion: autoscaling.k8s.io/v1
kind: VerticalPodAutoscaler
metadata:
  name: api-gateway-vpa
  namespace: agentic-search
spec:
  targetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: api-gateway
  updatePolicy:
    updateMode: "Auto"
```

## Troubleshooting

### Common Issues

#### Pod Startup Failures
```bash
# Check pod logs
kubectl logs -f deployment/api-gateway -n agentic-search

# Check pod events
kubectl describe pod <pod-name> -n agentic-search
```

#### GPU Resource Issues
```bash
# Check GPU availability
kubectl get nodes -o json | jq '.items[].status.allocatable."nvidia.com/gpu"'

# Check GPU usage
kubectl top nodes
```

#### Storage Issues
```bash
# Check persistent volumes
kubectl get pv

# Check persistent volume claims
kubectl get pvc -n agentic-search
```

### Performance Tuning

#### Elasticsearch Tuning
```yaml
env:
- name: ES_JAVA_OPTS
  value: "-Xms4g -Xmx4g"
- name: discovery.type
  value: "single-node"
```

#### Redis Tuning
```yaml
command:
- redis-server
- /conf/redis.conf
- --maxmemory
- "2gb"
- --maxmemory-policy
- "allkeys-lru"
```

#### LLM Service Tuning
```yaml
env:
- name: GPU_MEMORY_UTILIZATION
  value: "0.9"
- name: MAX_BATCH_SIZE
  value: "32"
```

## Maintenance

### Rolling Updates
```bash
# Update API Gateway
kubectl set image deployment/api-gateway api-gateway=agentic-search/api-gateway:v2.0.0 -n agentic-search

# Monitor rollout
kubectl rollout status deployment/api-gateway -n agentic-search
```

### Backup and Recovery
```bash
# Create manual snapshot
kubectl create job --from=cronjob/es-snapshot manual-snapshot -n agentic-search

# Restore from snapshot
kubectl exec -it elasticsearch-0 -n agentic-search -- curl -X POST "localhost:9200/_snapshot/backup/snapshot_20240101/_restore"
```

### Log Management
```bash
# Enable log rotation
kubectl patch deployment api-gateway -n agentic-search -p '{"spec":{"template":{"spec":{"containers":[{"name":"api-gateway","env":[{"name":"RUST_LOG","value":"info"}]}]}}}}'
```
