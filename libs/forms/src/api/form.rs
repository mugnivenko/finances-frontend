use crate::{FieldNode, LogicNodeBuilder};

pub trait Form: Clone + PartialEq + Send + Sync + 'static {
    const NAME: &'static str;

    type Fields: Copy;

    #[must_use]
    fn fields(node: FieldNode<Self>) -> Self::Fields;
}

#[must_use]
pub fn form<Model: Form>(initial: Model) -> Model::Fields {
    Model::fields(FieldNode::root(Model::NAME, initial, LogicNodeBuilder::new().build()))
}
