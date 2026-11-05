use crate::FieldNode;

pub trait Form: Clone + PartialEq + Send + Sync + 'static {
    type Fields: Copy;

    #[must_use]
    fn fields(node: FieldNode<Self>) -> Self::Fields;
}

#[must_use]
pub fn form<Model: Form>(initial: Model) -> Model::Fields {
    Model::fields(FieldNode::root(initial, Vec::new(), Vec::new()))
}
