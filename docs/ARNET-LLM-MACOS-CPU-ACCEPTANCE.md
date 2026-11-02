# ARNET LLM — macOS CPU native inference acceptance

This PR adds a *dedicated* macOS ARM64 (Apple Silicon) CI acceptance job, separate from normal repository PR CI. It tests the exact existing \`NativeEngine::generate\` subprocess path with a real, verified GGUF model.

**Pin:** Official ggml-org/llama.cpp release \`b12038\`, macOS ARM64 (Apple Silicon) tar.gz, exactly 16,513,855 bytes, published asset SHA-256 \`29edaa4ede66b305c080dad0856724d527c0161c94b9326d38a0b305ca747322\`.

**Test model:** ggml-org/tiny-llamas \`stories15M-q4_0.gguf\`, exact SHA-256 \`6151b1929d7f5aa3385d9ddef3393e55587c0a55de661562322bc51dfda93a04\`. The model is solely a smoke fixture.

The test checks that the GitHub runner is Darwin x86_64; hashes the official archive *before* temporary extraction; hashes the real GGUF; runs the native subprocess via ARNET's existing ignored Rust acceptance test. No API keys, clouds, Ollama or externally accessible services. It uses GitHub-hosted macOS CPU resources and may consume premium GitHub Actions minutes.

**NOT proven by this PR:** Apple Silicon/Metal/Apple GPU, macOS installer/permission/signing/notarization, regular user UI, GPU speed-ups, good general assistant quality or model license permissions for arbitrary downloadable models. macOS user installer remains blocked in AI Connect pending separate development. As with other third-party code, correct SHA-256 is not itself a guarantee of security.
