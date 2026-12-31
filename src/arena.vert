#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Projection;
uniform mat4 SunVP;
varying highp vec3 world;
varying mediump vec4 tint;
varying highp vec4 norm;
varying highp vec3 lightCoord;
void main(){
  world=position;
  tint=vec4(color0.rgb/255.0,texcoord.x);
  norm=normal;
  lightCoord=(SunVP*vec4(position,1.0)).xyz*0.5+0.5;
  gl_Position=Projection*vec4(position,1.0);
}
