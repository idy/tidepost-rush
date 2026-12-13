in vec3 vertexPosition;
in vec3 vertexNormal;
in vec3 vertexColor;
uniform vec4 rows[4];
uniform vec4 sun;
uniform vec4 mist;
uniform vec4 effect;
out vec3 ink;

void main() {
    mat4 clip = mat4(rows[0], rows[1], rows[2], rows[3]);
    gl_Position = clip * vec4(vertexPosition, 1.0);
    vec3 normal = vertexNormal;
    float ndl = dot(normal, sun.xyz);
    float lit = smoothstep(-0.12, 0.14, ndl) * 0.56 + max(ndl, 0.0) * 0.44;
    vec3 shade = vec3(0.56, 0.68, 0.83) + 0.10 * normal.y;
    vec3 glow = vec3(1.15, 1.08, 0.96);
    vec3 color = vertexColor * mix(shade, glow, lit) + vec3(0.012,0.018,0.042);
    float rim = 1.0 - abs(dot(normal, vec3(effect.x,0.0,effect.y)));
    color += max(0.0, ndl + 0.18) * pow(max(rim,0.0), 4.0) * sun.w * vec3(0.54,0.68,0.72);
    color = mix(color, color * vec3(0.81,0.84,1.13) + vec3(0.025,0.012,0.03), mist.w);
    color = mix(color,vec3(1.0,0.95,0.78),effect.z);
    float fog = smoothstep(14.0,62.0,gl_Position.w);
    ink = mix(color,mist.rgb,fog * 0.89);
    if (effect.w > 0.5) gl_Position.z = gl_Position.z * 0.20 - gl_Position.w * 0.79;
}
