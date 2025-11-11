in vec3 position;
uniform mat4 transformation;
out vec4 v_color;

void main() {
    gl_Position = transformation * vec4(position, 1.0);
    v_color = vec4(1.0, 1.0, 1.0, 1.0);
}
