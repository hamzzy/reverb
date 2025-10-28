#!/bin/bash
# scripts/setup_dev_environment.sh

set -e

echo "Setting up development environment..."

# Install Rust
if ! command -v cargo &> /dev/null; then
    echo "Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
fi

# Install Python 3.11
if ! command -v python3.11 &> /dev/null; then
    echo "Installing Python 3.11..."
    if [[ "$OSTYPE" == "darwin"* ]]; then
        # macOS
        brew install python@3.11
    else
        # Linux
        sudo apt-get update
        sudo apt-get install -y python3.11 python3.11-dev python3.11-venv
    fi
fi

# Install Docker
if ! command -v docker &> /dev/null; then
    echo "Installing Docker..."
    if [[ "$OSTYPE" == "darwin"* ]]; then
        # macOS - install Docker Desktop
        echo "Please install Docker Desktop from https://www.docker.com/products/docker-desktop/"
    else
        # Linux
        curl -fsSL https://get.docker.com -o get-docker.sh
        sh get-docker.sh
        sudo usermod -aG docker $USER
    fi
fi

# Install kubectl
if ! command -v kubectl &> /dev/null; then
    echo "Installing kubectl..."
    if [[ "$OSTYPE" == "darwin"* ]]; then
        brew install kubectl
    else
        curl -LO "https://dl.k8s.io/release/$(curl -L -s https://dl.k8s.io/release/stable.txt)/bin/linux/amd64/kubectl"
        sudo install -o root -g root -m 0755 kubectl /usr/local/bin/kubectl
    fi
fi

# Install Helm
if ! command -v helm &> /dev/null; then
    echo "Installing Helm..."
    if [[ "$OSTYPE" == "darwin"* ]]; then
        brew install helm
    else
        curl https://raw.githubusercontent.com/helm/helm/main/scripts/get-helm-3 | bash
    fi
fi

# Create Python virtual environment
echo "Creating Python virtual environment..."
python3.11 -m venv venv
source venv/bin/activate
pip install --upgrade pip

# Install Python dependencies
pip install -r llm-service/requirements.txt
pip install -r requirements-dev.txt

# Install Rust tools
echo "Installing Rust tools..."
cargo install cargo-watch cargo-tarpaulin

echo "Development environment setup complete!"
echo "Run 'source venv/bin/activate' to activate Python environment"
