# Changelog

## [0.1.1](https://github.com/ekini/wano/compare/v0.1.0...v0.1.1) (2026-12-31)


### Bug Fixes

* **daemon:** only reapply when the matching profile changes ([9164a9e](https://github.com/ekini/wano/commit/9164a9e8a9f149a9a47c8f8deec1d22f5b1aab1f))
* **daemon:** reapply when the same outputs are replugged ([407cb7e](https://github.com/ekini/wano/commit/407cb7ee289a2ff1c0fb05a8b8e082b72c44ccab))
* **daemon:** watch the config directory before the first save ([df3cd2f](https://github.com/ekini/wano/commit/df3cd2f401be8a7e6dc0d3b08f5cdd089cea4238))
* don't hang when an apply is cancelled ([f491625](https://github.com/ekini/wano/commit/f491625b6f4e74181fa371bc8f124c85789d91eb))
* don't suggest a name taken by another desk's profile ([0e2243d](https://github.com/ekini/wano/commit/0e2243d67a0be106f1037940682ce7c7115d94b4))
* keep a symlinked config a symlink when saving ([8dac467](https://github.com/ekini/wano/commit/8dac4670f6fa38d9acd96d3f16ff2fd9d24444e4))
* **packaging:** build with Rust 1.95, which egui 0.38 needs ([6ed5d1c](https://github.com/ekini/wano/commit/6ed5d1c23895f79cedfdde46cb8532e0b3c0f8c1))
* round the scale steps when computing the logical size ([0da1ed7](https://github.com/ekini/wano/commit/0da1ed7c7946fe0aea508011e97e1f93337c4a93))
* **ui:** don't touch the outputs when reverting a saved profile ([cdbf60c](https://github.com/ekini/wano/commit/cdbf60c676173266de73c5de95c9d706dcad1691))
* **ui:** follow layout changes made outside the GUI ([d3992d9](https://github.com/ekini/wano/commit/d3992d929dd80062dce7f56fa2431d090aa3adfa))
* **ui:** keep profiles saved elsewhere when deleting one ([c4bead0](https://github.com/ekini/wano/commit/c4bead076d9314d60e7d8946a6228777bb40046e))
* **ui:** keep settings a profile leaves out ([5b5bb98](https://github.com/ekini/wano/commit/5b5bb989a151da67305c6f32bc094754b4d6fbb6))
* **ui:** leave no gaps and move nothing needlessly when settling ([3597ac9](https://github.com/ekini/wano/commit/3597ac981b9ea7cbedb700ae6409111459e6d898))
* **ui:** show config and apply errors in the status bar ([3c5885d](https://github.com/ekini/wano/commit/3c5885dbaa5b2c3426a9c35990cbf82dc24cf4b7))

## 0.1.0 (2026-11-20)


### Features

* add release-please ([119b3bc](https://github.com/ekini/wano/commit/119b3bccaeac298e9639758bb74efc39546f7563))
