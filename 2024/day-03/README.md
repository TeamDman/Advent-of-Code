# Installing Burn + CUDA support

```pwsh
$env:TORCH_CUDA_VERSION="cu121"
cargo clean
cargo build
```

Then to use it

```rust
use burn_tch::LibTorchDevice;
let device = LibTorchDevice::Cuda(0);
```