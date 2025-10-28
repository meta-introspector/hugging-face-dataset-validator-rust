use anyhow::Result;

pub trait PipelineFunctor<Input, Output> {
    fn map(&self, input: Input) -> Result<Output>;
}
