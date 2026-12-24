#version 330 core

layout (location = 0) in vec2 aPos;
layout (location = 1) in vec4 aCol;
layout (location = 2) in vec2 aUV;

uniform vec2 uRes;

out vec4 vCol;
out vec2 vUV;

void main() {
	vec2 pos = vec2(
		(aPos.x / uRes.x) * 2.0 - 1.0,
		1.0 - (aPos.y / uRes.y) * 2.0
	);

	gl_Position = vec4(pos, 0.0, 1.0);

	vCol = aCol;
	vUV = aUV;
}
