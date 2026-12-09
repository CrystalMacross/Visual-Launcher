#version 330
#extension GL_ARB_separate_shader_objects : require

// CPVP Essentials - Motion Blur (Minecraft 26.4)
// Mixes the new frame with the previous result. The red channel of the 1x1 "Param" texture holds how much
// of the previous picture stays (0..1); the mod writes it when it changes, corrected for the frame rate.

uniform sampler2D InSampler;
uniform sampler2D PrevSampler;
uniform sampler2D ParamSampler;

layout(location = 0) in vec2 texCoord;

layout(location = 0) out vec4 fragColor;

void main() {
    vec3 current = texture(InSampler, texCoord).rgb;
    vec4 previous = texture(PrevSampler, texCoord);

    // A freshly created history target is fully transparent: then there is nothing to blend with yet.
    float keep = texture(ParamSampler, vec2(0.5, 0.5)).r * step(0.5, previous.a);

    vec3 diff = current - previous.rgb;
    vec3 move = diff * (1.0 - keep);
    // The targets have 8 bits per channel. Always move at least one step towards the new frame,
    // otherwise faint ghost images would never fade out completely.
    vec3 minimal = sign(diff) * min(abs(diff), vec3(1.0 / 255.0));
    move = mix(minimal, move, step(vec3(1.0 / 255.0), abs(move)));

    fragColor = vec4(previous.rgb + move, 1.0);
}
