in vec4 v_color;
out vec4 fragColor;
uniform vec2 roundedCornerCenter;
uniform float roundedCornerRadius;
uniform float roundedCornerAngleFrom;
uniform float roundedCornerAngleTill;

#define PI 3.14159265359
#define MOD(a, b) (a) - (b) * floor((a) / (b))

void main() {
    if (length(gl_FragCoord.xy - roundedCornerCenter) > roundedCornerRadius) {
        float angle = atan(
            gl_FragCoord.y - roundedCornerCenter.y,
            gl_FragCoord.x - roundedCornerCenter.x
        );
        float dFrom = MOD(angle - roundedCornerAngleFrom, PI * 2.0);
        float dTill = MOD(roundedCornerAngleTill - angle, PI * 2.0);
        if (dFrom < PI && dTill < PI) discard;
        fragColor = v_color;
    } else {
        fragColor = v_color;
    }
} 
