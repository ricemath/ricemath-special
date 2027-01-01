I will inspect the wasm number-form generator, bindings, and coverage checks against the task packet.
I will preserve existing function signatures and fixtures and use generated wrappers for new forms.
I will run focused package, coverage, and lint checks; the full gate is reserved for the factory.
The prerequisites exist. Existing bindings use camelCase inside f64/f32 namespaces; I am checking C exports to reuse checked conversion forms without changing plain calls.
Added a failing Node test for missing gamma forms and invalid exact inputs. I will generate metadata and declarations from the shared index and reuse the checked C ABI exports where available.
