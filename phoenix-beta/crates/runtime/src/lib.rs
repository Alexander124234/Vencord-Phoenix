mod manifest;

use std::{
    collections::BTreeMap,
    fmt,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use rquickjs::{Context, Function, Object, Runtime as QuickJsRuntime};

pub use manifest::{ManifestError, PluginManifest};

pub const MAX_PLUGIN_SOURCE_BYTES: usize = 1_048_576;
const QUICKJS_HEAP_LIMIT: usize = 32 * 1024 * 1024;
const QUICKJS_STACK_LIMIT: usize = 512 * 1024;
const PLUGIN_EXECUTION_LIMIT: Duration = Duration::from_millis(750);

const BOOTSTRAP: &str = r#"
(() => {
    const registry = new Map();
    const host = globalThis.__vencordPhoenixHost;

    const makeLogger = (plugin) => {
        const write = (level, args) => {
            host.__log(level, plugin, args.map(value => {
                try {
                    return typeof value === "string" ? value : String(value);
                } catch {
                    return "[unprintable value]";
                }
            }).join(" "));
        };

        return Object.freeze({
            debug: (...args) => write("debug", args),
            info: (...args) => write("info", args),
            warn: (...args) => write("warn", args),
            error: (...args) => write("error", args)
        });
    };

    globalThis.VencordPhoenix = Object.freeze({
        version: "0.1.0",

        registerPlugin(definition) {
            if (definition === null || typeof definition !== "object") {
                throw new TypeError("registerPlugin expects a plugin object");
            }

            if (typeof definition.name !== "string" || !definition.name.trim()) {
                throw new TypeError("plugin name is required");
            }

            const name = definition.name.trim();
            if (registry.has(name)) {
                throw new Error("plugin already registered: " + name);
            }

            const api = Object.freeze({ log: makeLogger(name) });
            const entry = { definition, api, started: false };
            registry.set(name, entry);

            try {
                if (typeof definition.start === "function") {
                    definition.start(api);
                }
                entry.started = true;
            } catch (error) {
                registry.delete(name);
                throw error;
            }
        },

        unregisterPlugin(name) {
            const entry = registry.get(name);
            if (!entry) return false;

            try {
                if (entry.started && typeof entry.definition.stop === "function") {
                    entry.definition.stop(entry.api);
                }
            } finally {
                registry.delete(name);
            }

            return true;
        },

        hasPlugin(name) {
            return registry.has(name);
        },

        pluginNames() {
            return Array.from(registry.keys());
        }
    });
})();
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    fn from_js(value: &str) -> Self {
        match value {
            "debug" => Self::Debug,
            "warn" => Self::Warn,
            "error" => Self::Error,
            _ => Self::Info,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogRecord {
    pub plugin: String,
    pub level: LogLevel,
    pub message: String,
}

pub trait PluginHost: Send + Sync + 'static {
    fn log(&self, record: LogRecord);
}

#[derive(Default)]
pub struct ConsoleHost;

impl PluginHost for ConsoleHost {
    fn log(&self, record: LogRecord) {
        println!(
            "[VencordPhoenix][{}][{:?}] {}",
            record.plugin, record.level, record.message
        );
    }
}

#[derive(Debug)]
pub enum EngineError {
    Manifest(ManifestError),
    QuickJs(String),
    DuplicatePlugin(String),
    MissingRegistration(String),
    PluginNotLoaded(String),
    SourceTooLarge { actual: usize, maximum: usize },
}

impl fmt::Display for EngineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest(error) => write!(formatter, "plugin metadata: {error}"),
            Self::QuickJs(error) => write!(formatter, "QuickJS: {error}"),
            Self::DuplicatePlugin(name) => write!(formatter, "plugin already loaded: {name}"),
            Self::MissingRegistration(name) => {
                write!(
                    formatter,
                    "plugin source did not register the manifest name: {name}"
                )
            }
            Self::PluginNotLoaded(name) => write!(formatter, "plugin is not loaded: {name}"),
            Self::SourceTooLarge { actual, maximum } => write!(
                formatter,
                "plugin source is {actual} bytes; the limit is {maximum} bytes"
            ),
        }
    }
}

impl std::error::Error for EngineError {}

impl From<ManifestError> for EngineError {
    fn from(value: ManifestError) -> Self {
        Self::Manifest(value)
    }
}

#[derive(Debug)]
struct ExecutionBudget {
    origin: Instant,
    deadline_ns: AtomicU64,
}

impl ExecutionBudget {
    fn new() -> Self {
        Self {
            origin: Instant::now(),
            deadline_ns: AtomicU64::new(0),
        }
    }

    fn restart(&self) {
        let elapsed = u64::try_from(self.origin.elapsed().as_nanos()).unwrap_or(u64::MAX);
        let budget = u64::try_from(PLUGIN_EXECUTION_LIMIT.as_nanos()).unwrap_or(u64::MAX);
        self.deadline_ns
            .store(elapsed.saturating_add(budget), Ordering::Relaxed);
    }

    fn expired(&self) -> bool {
        let elapsed = u64::try_from(self.origin.elapsed().as_nanos()).unwrap_or(u64::MAX);
        elapsed > self.deadline_ns.load(Ordering::Relaxed)
    }
}

pub struct Engine {
    // Drop the context before its QuickJS runtime.
    context: Context,
    _runtime: QuickJsRuntime,
    host: Arc<dyn PluginHost>,
    budget: Arc<ExecutionBudget>,
    plugins: BTreeMap<String, PluginManifest>,
}

impl Engine {
    pub fn new(host: Arc<dyn PluginHost>) -> Result<Self, EngineError> {
        let runtime =
            QuickJsRuntime::new().map_err(|error| EngineError::QuickJs(error.to_string()))?;
        runtime.set_max_stack_size(QUICKJS_STACK_LIMIT);
        runtime.set_memory_limit(QUICKJS_HEAP_LIMIT);

        let budget = Arc::new(ExecutionBudget::new());
        let watchdog = Arc::clone(&budget);
        runtime.set_interrupt_handler(Some(Box::new(move || watchdog.expired())));

        let context =
            Context::full(&runtime).map_err(|error| EngineError::QuickJs(error.to_string()))?;

        let mut engine = Self {
            context,
            _runtime: runtime,
            host,
            budget,
            plugins: BTreeMap::new(),
        };

        engine.install_api()?;
        Ok(engine)
    }

    fn install_api(&mut self) -> Result<(), EngineError> {
        self.budget.restart();

        self.context
            .with(|ctx| -> rquickjs::Result<()> {
                let host = Object::new(ctx.clone())?;
                let logger = Arc::clone(&self.host);

                host.set(
                    "__log",
                    Function::new(
                        ctx.clone(),
                        move |level: String, plugin: String, message: String| {
                            logger.log(LogRecord {
                                plugin,
                                level: LogLevel::from_js(&level),
                                message,
                            });
                        },
                    )?,
                )?;

                ctx.globals().set("__vencordPhoenixHost", host)?;
                let _: rquickjs::Value<'_> = ctx.eval(BOOTSTRAP)?;
                Ok(())
            })
            .map_err(|error| EngineError::QuickJs(error.to_string()))
    }

    /// Evaluate one self-contained plugin file and start its registered plugin.
    pub fn load_plugin(&mut self, source: &str) -> Result<PluginManifest, EngineError> {
        if source.len() > MAX_PLUGIN_SOURCE_BYTES {
            return Err(EngineError::SourceTooLarge {
                actual: source.len(),
                maximum: MAX_PLUGIN_SOURCE_BYTES,
            });
        }

        let manifest = PluginManifest::parse(source)?;
        if self.plugins.contains_key(&manifest.name) {
            return Err(EngineError::DuplicatePlugin(manifest.name));
        }

        self.budget.restart();
        let plugin_name = manifest.name.clone();

        let result = self.context.with(|ctx| -> rquickjs::Result<bool> {
            let _: rquickjs::Value<'_> = ctx.eval(source)?;
            let has_plugin: Function<'_> = ctx.eval("(name) => VencordPhoenix.hasPlugin(name)")?;
            has_plugin.call((plugin_name.clone(),))
        });

        match result {
            Ok(true) => {
                self.plugins.insert(manifest.name.clone(), manifest.clone());
                Ok(manifest)
            }
            Ok(false) => Err(EngineError::MissingRegistration(manifest.name)),
            Err(error) => {
                self.rollback_registration(&manifest.name);
                Err(EngineError::QuickJs(error.to_string()))
            }
        }
    }

    /// Stop a plugin and remove its registration. Returns an error if its stop callback throws.
    pub fn unload_plugin(&mut self, name: &str) -> Result<(), EngineError> {
        if !self.plugins.contains_key(name) {
            return Err(EngineError::PluginNotLoaded(name.to_owned()));
        }

        self.budget.restart();
        let result = self.context.with(|ctx| -> rquickjs::Result<bool> {
            let unregister: Function<'_> =
                ctx.eval("(name) => VencordPhoenix.unregisterPlugin(name)")?;
            unregister.call((name.to_owned(),))
        });

        // unregisterPlugin removes the JS entry in a finally block, even if stop() throws.
        self.plugins.remove(name);
        result
            .map(|_| ())
            .map_err(|error| EngineError::QuickJs(error.to_string()))
    }

    pub fn plugins(&self) -> Vec<PluginManifest> {
        self.plugins.values().cloned().collect()
    }

    fn rollback_registration(&mut self, name: &str) {
        self.budget.restart();
        let _ = self.context.with(|ctx| -> rquickjs::Result<bool> {
            let unregister: Function<'_> =
                ctx.eval("(name) => VencordPhoenix.unregisterPlugin(name)")?;
            unregister.call((name.to_owned(),))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct TestHost {
        records: Mutex<Vec<LogRecord>>,
    }

    impl PluginHost for TestHost {
        fn log(&self, record: LogRecord) {
            self.records
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(record);
        }
    }

    const SAMPLE: &str = r#"
        // @name Test Plugin
        // @description Exercises the beta runtime
        // @version 0.1.0

        VencordPhoenix.registerPlugin({
            name: "Test Plugin",
            start(api) {
                api.log.info("plugin started");
            },
            stop(api) {
                api.log.info("plugin stopped");
            }
        });
    "#;

    #[test]
    fn loads_starts_and_unloads_a_plugin() {
        let host = Arc::new(TestHost::default());
        let mut engine = Engine::new(host.clone()).unwrap();

        let manifest = engine.load_plugin(SAMPLE).unwrap();
        assert_eq!(manifest.name, "Test Plugin");
        assert_eq!(engine.plugins().len(), 1);

        engine.unload_plugin("Test Plugin").unwrap();
        assert!(engine.plugins().is_empty());

        let records = host
            .records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].level, LogLevel::Info);
        assert_eq!(records[0].message, "plugin started");
        assert_eq!(records[1].message, "plugin stopped");
    }

    #[test]
    fn rejects_duplicate_plugins() {
        let host = Arc::new(TestHost::default());
        let mut engine = Engine::new(host).unwrap();

        engine.load_plugin(SAMPLE).unwrap();
        let error = engine.load_plugin(SAMPLE).unwrap_err();

        assert!(matches!(error, EngineError::DuplicatePlugin(_)));
    }

    #[test]
    fn rejects_plugins_without_registration() {
        let host = Arc::new(TestHost::default());
        let mut engine = Engine::new(host).unwrap();

        let error = engine
            .load_plugin("// @name Missing Registration\nconst value = 42;")
            .unwrap_err();

        assert!(matches!(error, EngineError::MissingRegistration(_)));
    }

    #[test]
    fn rejects_sources_over_the_size_limit() {
        let host = Arc::new(TestHost::default());
        let mut engine = Engine::new(host).unwrap();
        let source = format!("// @name Large\n{}", " ".repeat(MAX_PLUGIN_SOURCE_BYTES));

        let error = engine.load_plugin(&source).unwrap_err();
        assert!(matches!(error, EngineError::SourceTooLarge { .. }));
    }

    #[test]
    fn rolls_back_a_plugin_that_throws_during_start() {
        let host = Arc::new(TestHost::default());
        let mut engine = Engine::new(host).unwrap();
        let source = r#"
            // @name Broken Plugin
            VencordPhoenix.registerPlugin({
                name: "Broken Plugin",
                start() { throw new Error("startup failed"); }
            });
        "#;

        assert!(engine.load_plugin(source).is_err());
        assert!(engine.plugins().is_empty());
    }
}
