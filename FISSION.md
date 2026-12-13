# Fission's Vello fork

`fission-integration-0.5` is the integration branch for Fission's sparse
renderers on wgpu 30. Start new fixes here, not on an individual application's
old topic branch. This branch merges upstream Vello at `ffdf0eec` into
`e4e78bad`, preserving the history of the previous integration.

The unversioned `fission-integration` branch remains compatible with Fission
consumers requiring the 0.2 renderer packages on wgpu 29. Moving that ref to
0.5 would break those Git consumers when resolving without a lockfile. Upgrade
the two sparse renderer packages, wgpu, and Fission's renderer adapters together.

## Reconciled branches

The integration includes the following histories:

| Branch | Integrated behavior |
| --- | --- |
| `worka/dynamic-gpu-buffers` | Historical mobile dispatch and buffer work; retained where applicable to the active renderer. |
| `fission/sparse-strips` | Sparse CPU/GPU rendering, colour matrices and filter chains, backdrop filters, opposite-parity backdrop children, and fallible image uploads. |
| `codex/swiftshader-buffer-upload-20261111` | Unmapped transient upload buffers and queue-based layer configuration updates. |
| `codex/zoffice-release-vello-staging` | Bounded strip uploads, distinct scheduled strip ranges, batched queue submissions, and texture row-pitch handling. |
| `fix-webgpu-fallback-diagnostics` | History reconciled; its remaining Classic-only changes are deliberately superseded, not restored. |

The last branch's unique changes are the Classic profiled-PTCL allocation fix
and Classic release metadata. Commit `b5cd67cc` deliberately retired the Classic
workload-profile allocator when Fission adopted the sparse renderers. Classic
now lives under `research/`; Fission does not depend on it. Reintroducing that
allocator would revive an unused architecture, not restore an active sparse
renderer feature. The reconciliation merge records that decision explicitly.

## Changes for the upstream 0.5 API

- Both CPU and GPU use stateless draws. Fission filter functions lower into
  upstream's linear primitive chains, including its anisotropic blur support.
  Colour matrices are shared by the CPU and shader implementations.
  The multithreaded CPU dispatcher still omits unsupported filters; it
  leaves the contents and their position intact.
- Backdrops capture only the existing contents of the current layer. CPU
  filter execution follows completed dependencies. GPU layer parity follows
  composition nesting, including children moved into a backdrop snapshot.
- Pixmaps use the renderer's atlas cache. An application can opt into
  `Resources::set_pixmap_allocation_fallback` to skip a pixmap that does
  not fit, report it and retry later. The default still returns an error.
  Leave one pixel on each edge of the atlas page for sampler padding;
  the largest pixmap dimension on a 4096-pixel page is 4094.
- Native wgpu retains its staging belt. WebGPU uploads use unmapped buffers,
  bounded strip transfers in execution order and row-pitch-aware texture
  writes. The `bounded_uploads` feature exercises that path on native wgpu.
  Submit each frame's encoder before recording the next one.

## Validation

Run the active renderer unit suites from the Fission checkout, using its normal
Cargo target and cache directories:

```sh
cargo test --locked --manifest-path third_party/vello/Cargo.toml \
  -p fission-vello-common -p fission-vello-cpu -p fission-vello-gpu \
  --features fission-vello-cpu/multithreading \
  --lib --test backdrop_filter -- --test-threads=1
```

Fetch the real Git LFS reference images before running image comparisons;
pointer files are not PNGs. Also test the bounded upload path on a native
device, and check the WebGPU and WebGL builds. A native run is not evidence
of browser or graphics-driver compatibility.

```sh
git -C third_party/vello lfs pull \
  --include='vello_tests/snapshots/*.png,vello_tests/tests/assets/*,assets/*/*.ttf'
cargo test --locked --manifest-path third_party/vello/Cargo.toml \
  -p vello_tests --test tests -- filter:: gpu_schedule:: --test-threads=1
cargo test --locked --manifest-path third_party/vello/Cargo.toml \
  -p vello_tests --features vello_gpu/bounded_uploads --test tests \
  -- filter:: gpu_schedule:: external_texture:: wgpu_resource_texture:: \
  wgpu_texture_target:: --test-threads=1
cargo check --locked --manifest-path third_party/vello/Cargo.toml \
  -p fission-vello-gpu --features webgl --target wasm32-unknown-unknown
```

## Updating Fission

Fission's `.gitmodules` and both renderer dependencies track the same
`fission-integration-0.5` branch. Cargo uses the fork as a standalone Git
source so that downstream Git users need not resolve packages through a
nested submodule workspace. Do not mix path and Git sources: that links
different copies of the shared Vello types.

The five packages in that graph explicitly declare this workspace as their
root. Keep those declarations: external Git consumers can put `CARGO_HOME`
inside their own workspace, where Cargo's cached workspace lookup can otherwise
try to inherit manifest fields from the consumer instead of Vello.

Before publishing Fission crates that depend on new fork behavior, publish the
changed fork packages and update Fission's registry version requirements. A
passing submodule build does not test the versions a crates.io consumer gets.

Git still records the tested submodule commit. A tracking branch is the source
of updates, not permission to change a build's source halfway through it:

```sh
git submodule update --init --recursive
git submodule update --remote third_party/vello
cargo update -p fission-vello-cpu -p fission-vello-gpu
# Review and test the update, then commit both Cargo.lock and the gitlink.
scripts/check_vello_fork.sh
```

Keep the regression tests with each fix. Do not assume that sharing ancestry
alone proves the behavior still works, and do not roll the integration branch
back to an individual application's old topic branch.
