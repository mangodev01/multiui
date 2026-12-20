#version 330 core

layout (location = 0) in vec2 aPos;
layout (location = 1) in vec4 aCol;

uniform vec2 uRes;
out vec4 vCol;

void main() {
	vec2 pos = (aPos / uRes) * 2.0 - 1.0;
	pos.y = -pos.y;

	gl_Position = vec4(pos, 0.0, 1.0);

	vCol = aCol;
}
