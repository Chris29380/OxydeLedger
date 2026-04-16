use wasmer::{Instance, Module, Store, TypedFunction, imports};
use oxide_types::Aggregate;
use crate::{EventEnvelope, OxideError};

pub struct Plugin {
    instance: Instance,
    store: Store,
}

impl Plugin {
    pub fn new(wasm_bytes: &[u8]) -> Result<Self, OxideError> {
        let mut store = Store::default();
        let module = Module::new(&store, wasm_bytes)
            .map_err(|e| OxideError::PluginError(format!("Failed to compile WASM: {}", e)))?;
        
        let import_object = imports! {};
        let instance = Instance::new(&mut store, &module, &import_object)
            .map_err(|e| OxideError::PluginError(format!("Failed to instantiate WASM: {}", e)))?;

        Ok(Self { instance, store })
    }

    pub fn call_process_event<A: Aggregate>(&mut self, _envelope: &EventEnvelope<A::Event>) -> Result<(), OxideError> {
        // En vrai ERP, on passerait les données via la mémoire partagée du WASM
        let func: TypedFunction<(), ()> = self.instance.exports.get_typed_function(&self.store, "on_event")
            .map_err(|e| OxideError::PluginError(format!("WASM function not found: {}", e)))?;

        func.call(&mut self.store)
            .map_err(|e| OxideError::PluginError(format!("WASM call failed: {}", e)))?;
            
        Ok(())
    }
}

pub struct PluginManager<A: Aggregate> {
    plugins: Vec<Plugin>,
    _phantom: std::marker::PhantomData<A>,
}

impl<A: Aggregate> PluginManager<A> {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn add_plugin(&mut self, wasm_bytes: &[u8]) -> Result<(), OxideError> {
        let plugin = Plugin::new(wasm_bytes)?;
        self.plugins.push(plugin);
        Ok(())
    }

    pub fn run_plugins(&mut self, envelope: &EventEnvelope<A::Event>) -> Result<(), OxideError> {
        for plugin in &mut self.plugins {
            plugin.call_process_event::<A>(envelope)?;
        }
        Ok(())
    }
}
