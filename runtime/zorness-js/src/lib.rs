use quickjs_oxide::engine::api::core::Runtime;

pub struct JsEngine {
    runtime: Runtime,
}

impl JsEngine {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let runtime = Runtime::new();
        Ok(Self { runtime })
    }

    pub fn eval(&mut self, source: &str) -> Result<String, Box<dyn std::error::Error>> {
        let context = self.runtime.new_context()?;
        let result = context.eval(source)?;
        Ok(self.runtime.print_value(&result)?)
    }
}
