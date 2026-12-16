//! What the things on the stage are made of: a material with a short shader, because
//! browsers take long over the one that comes with Bevy.

use bevy::{
    asset::embedded_asset,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "matter.wesl");
    embedded_asset!(app, "matter_shadow.wesl");
    app.add_plugins(MaterialPlugin::<Matter>::default());
}

/// Rough and matt. The shader knows one sun and one lamp.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Matter {
    #[uniform(0)]
    pub colour: LinearRgba,
    #[uniform(0)]
    pub emissive: LinearRgba,
    /// 0 for what shows its colour as it is, without light and mist.
    #[uniform(0)]
    lit: f32,
    /// Colours both what is lit and what shines by itself.
    #[texture(1)]
    #[sampler(2)]
    picture: Option<Handle<Image>>,
    /// Where the picture is clear, nothing is.
    cut_out: bool,
}

impl Matter {
    pub fn plain(colour: Color) -> Self {
        Self {
            colour: colour.to_linear(),
            emissive: LinearRgba::BLACK,
            lit: 1.0,
            picture: None,
            cut_out: false,
        }
    }

    pub fn flat(colour: Color) -> Self {
        Self { lit: 0.0, ..Self::plain(colour) }
    }

    pub fn textured(picture: Handle<Image>) -> Self {
        Self { picture: Some(picture), ..Self::plain(Color::WHITE) }
    }

    pub fn show(&mut self, picture: &Handle<Image>) {
        self.picture = Some(picture.clone());
    }

    /// A figure in the shape of its picture, with some light of its own.
    pub fn figure(picture: Handle<Image>, emissive: LinearRgba) -> Self {
        Self { emissive, cut_out: true, ..Self::textured(picture) }
    }
}

impl Material for Matter {
    fn fragment_shader() -> ShaderRef {
        "embedded://eternal_sleep/matter.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://eternal_sleep/matter_shadow.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        if self.cut_out { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque }
    }

    /// Figures are cards that can be seen from behind.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}
