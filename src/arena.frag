#version 100
precision highp float;
varying vec3 world;
varying mediump vec4 tint;
varying vec4 norm;
varying vec3 lightCoord;
uniform sampler2D Stone;
uniform sampler2D Shadow;
uniform sampler2D Sky;
uniform vec3 Eye;
uniform vec3 Sun;
uniform vec3 Hue;
uniform vec3 Focus;
uniform vec3 Rival;
uniform vec4 Pulse;
float visibility(vec3 p){
   if(any(greaterThan(abs(p.xy-.5),vec2(.498))))return 1.;
   float s=0.;
   for(int i=-1;i<=1;i++){
      for(int j=-1;j<=1;j++){
         vec2 uv=p.xy+vec2(float(i),float(j))/1536.;
         vec2 depth=texture2D(Shadow,uv).rg;
         s+=step(p.z-.0014,depth.r+depth.g/255.);
      }
   }
   return s/9.;
}
float stone(vec2 st){return texture2D(Stone,st).g;}
vec3 specular(vec3 n,vec3 v,vec3 l,vec3 f,float rough){
    vec3 h=normalize(v+l);
    float nh=max(0.,dot(n,h));
    float nl=max(0.,dot(n,l));
    float nv=max(.001,dot(n,v));
    float a=rough*rough;
    float d=nh*nh*(a*a-1.)+1.;
    float k=(rough+1.)*(rough+1.)*.125;
    vec3 fresnel=f+(1.-f)*pow(1.-max(0.,dot(v,h)),5.);
    return fresnel*(a*a*nl)/max(.0001,12.566*d*d*(nv*(1.-k)+k)*(nl*(1.-k)+k));
}
vec3 fire(vec3 p,vec3 n,vec3 col,vec3 light){
    float r=length(p);
    return (col*.69+vec3(.106))*light*(.048+max(dot(p,n)/max(.01,r),0.))/(.14+r*r);
}
void main(){
    vec3 n=normalize(norm.xyz+vec3(.00001));
    vec3 v=normalize(Eye-world);
    if(dot(n,v)<0.)n=-n;
    vec3 col=pow(tint.rgb,vec3(2.2));
    float id=norm.w;
    bool metal=id<.5;
    bool ground=id>3.5;
    vec2 uv=ground?world.xz*.216:(world.zy+world.xy*.67)*.38;
    vec3 rock=texture2D(Stone,uv).rgb;
    float grain=stone(uv*4.);
    float detail=mix(rock.g,grain,.27);
    vec2 slope=vec2(stone(uv+vec2(.0012,0.))-rock.g,stone(uv+vec2(0.,.0012))-rock.g);
    float rough=metal?.23+detail*.34:.67;
    if(id>2.5){
       col*=pow(rock,vec3(1.69))*.49;
       n=normalize(n-vec3(slope.x,0.,slope.y)*(ground?2.4:1.6));
       if(ground)rough=mix(.24,.65,smoothstep(.22,.68,detail));
    }else if(metal){
       n=normalize(n+vec3(slope.x,0.,slope.y)*.47);
       col*=.47+detail*.78;
    }else{col*=.51+grain*1.14;}
    float nl=max(dot(n,Sun),0.);
    float fres=pow(1.-max(0.,dot(n,v)),3.);
    float shadow=visibility(lightCoord);
    vec3 sky=vec3(.33,.47,.72)*(.53+.47*n.y);
    vec3 F=metal?col*.86:vec3(.044);
    vec3 refl=reflect(-v,n);
    vec3 env=texture2D(Sky,clamp(vec2(.5+refl.x*.49,.59-refl.y*.59),.004,.995)).rgb;
    env=env*env*mix(.17,1.58,smoothstep(-.22,.12,refl.y));
    vec3 daylight=Hue*shadow;
    vec3 outCol=col*(sky*.46+daylight*nl*(metal?.58:1.14)+vec3(.012,.011,.014));
    outCol+=daylight*specular(n,v,Sun,F,rough)*1.78;
    outCol+=env*(metal?(F+.25*fres):vec3((.06+.94*fres)*(1.-rough)));
    vec3 key=normalize(vec3(.48,.72,.56));
    outCol+=vec3(.62,.8,1.12)*(specular(n,v,key,F,rough)*1.1+col*max(0.,dot(n,key))*.26);
    if(id<2.5){
        outCol+=fres*(.24+.73*nl)*mix(vec3(.33,.53,.83),Hue,smoothstep(-.29,.28,dot(n,Sun)));
    }
    vec3 torch=vec3(floor(world.x/4.5+.5)*4.5,1.32,-3.98);
    outCol+=fire(torch-world,n,col,vec3(2.52,.67,.1)*Pulse.w);
    outCol+=fire(Pulse.xyz-world,n,col,vec3(1.86,.62,.105)*max(0.,Pulse.y));
    if(ground){
       float a=distance(world.xz,Focus.xz);
       float b=distance(world.xz,Rival.xz);
       outCol*=1.-.86*exp(-5.*min(a*a,b*b));
       outCol*=.81+.19*exp(-.26*distance(world.xz,Focus.xz));
    }
    if(ground) {
       float vdist=distance(world.xz,Focus.xz);
       outCol *= .54+.46*exp(-vdist*.73);
       outCol += vec3(.56,.27,.08)*pow(max(dot(reflect(-v,n),Sun),0.),13.)*shadow;
    }
    outCol+=tint.a*vec3(1.4,.51,.115);
    outCol*=.71;
    outCol=outCol*(2.51*outCol+.03)/(outCol*(2.43*outCol+.59)+.14);
    vec3 mapped=pow(max(vec3(0.),outCol),vec3(.526));
    if(id>.5&&id<1.5)mapped=min(vec3(1.),tint.rgb*1.28);
    float fog=smoothstep(3.,16.,length(world-Eye))*.37;
    gl_FragColor=vec4(mix(mapped,vec3(.44,.49,.59)+Hue*.044,fog),1.);
}
