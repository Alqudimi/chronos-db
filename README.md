# ChronosDB: The Time-Travel State Engine for AI Agents ⏳🤖

**ChronosDB** is a high-performance, framework-agnostic state management engine designed specifically for AI agents. It enables **Time-Travel Debugging**, **State Branching**, and **Deterministic Replay** for complex reasoning chains.

[![CI](https://github.com/Alqudimi/chronos-db/actions/workflows/ci.yml/badge.svg)](https://github.com/Alqudimi/chronos-db/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## 🚀 Why ChronosDB?

Building autonomous agents is hard because their reasoning is often non-linear and non-deterministic. When an agent fails at step 50, re-running the whole chain is expensive and slow. 

ChronosDB solves this by providing a "Git-like" experience for agent states:
- **Snapshots**: Save the full state (context, memory, tool outputs) at every step.
- **Branching**: Fork a reasoning chain to explore alternative paths without losing the original state.
- **Time-Travel**: Revert to any past checkpoint, modify the context, and resume execution.
- **Performance**: Built in **Rust** for sub-millisecond persistence using an embedded key-value store.

## 🏗️ Architecture

- **Chronos Core (Rust)**: An optimized storage engine built on top of `sled` and `axum`.
- **Python SDK**: A lightweight wrapper to integrate with any agentic framework (LangChain, CrewAI, PydanticAI, etc.).
- **Content-Aware Storage**: Efficiently handles large context blobs with future support for delta-compression.

## 🛠️ Quick Start

### 1. Run the Core Engine (Docker)
```bash
docker build -t chronos-core .
docker run -p 8080:8080 chronos-core
```

### 2. Use the Python SDK
```python
from chronos_sdk import ChronosClient, ChronosAgentWrapper

client = ChronosClient("http://localhost:8080")
agent = ChronosAgentWrapper(client, "my-research-agent")

# Record a step
agent.record_step({
    "thought": "I should search for Rust trends.",
    "action": "search_tool",
    "result": "Rust is growing in AI infrastructure."
})

# Time-travel: Branch from a previous snapshot
new_branch = client.create_branch("alternative-path", source_snapshot_id="uuid-here")
```

## 📈 Roadmap

- [ ] **Delta-Compression**: Store only the differences between reasoning steps.
- [ ] **State Visualization**: A web dashboard to explore the reasoning DAG.
- [ ] **ZK-Attestations**: Verify state integrity for decentralized agent coordination.
- [ ] **Multi-Backend**: Support for S3 and PostgreSQL as storage backends.

## 🤝 Contributing

ChronosDB is an open-source project. We welcome contributions in Rust (Core) and Python (SDK/Integrations). Please see [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## 📄 License

MIT License. See [LICENSE](LICENSE) for details.
