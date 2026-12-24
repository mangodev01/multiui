#version 330 core

in vec4 vCol;
in vec2 vUV;

uniform sampler2D uTex;
uniform bool uUseTex;

out vec4 FragColor;

void main() {
	vec4 col = vCol;

	if (uUseTex) {
		col *= texture(uTex, vUV);
	}

	FragColor = col;
}
