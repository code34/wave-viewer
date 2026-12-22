#version 330 core
// Stage IDs match the patch rack. Only nodes on the path to VIDEO OUT run.
in vec2 uv;
out vec4 color;
uniform float u[128];
uniform sampler2D neighbors;
uniform int stage;
uniform sampler2D scene;
uniform sampler2D lastFrame;
uniform sampler2D held;

float hash(vec2 p){
    uvec2 q=uvec2(ivec2(p));
    uint v=q.x*1597334677u ^ q.y*3812015801u ^ uint(u[47]);
    v=(v^(v>>16u))*2246822519u;
    v=(v^(v>>13u))*3266489917u;
    return float(v^(v>>16u))/4294967296.;
}
vec3 src(vec2 p){return texture(scene,p).rgb;}
float luma(vec3 c){return dot(c,vec3(.2126,.7152,.0722));}
vec3 grid(vec2 p,vec2 size){
    vec2 cell=floor(p*size);
    vec2 a=(cell+.5)/size;
    vec2 d=1./size;
    vec2 f=fract(p*size);
    return mix(mix(src(a),src(a+vec2(d.x,0)),f.x),
               mix(src(a+vec2(0,d.y)),src(a+d),f.x),f.y);
}
vec3 bloom(vec2 p,float radius,float threshold){
    vec3 sum=vec3(0.);
    for(int i=0;i<16;i++){
        float a=float(i)*2.39996;
        vec2 delta=vec2(cos(a),sin(a))*radius*sqrt(float(i)/16.);
        vec3 b=src(p+delta/vec2(textureSize(scene,0)));
        sum+=b*max(0.,luma(b)-threshold*.35);
    }
    return sum*.15*min(1.,radius);
}
vec3 dust(vec2 p,float count,float life){
    float amount=0.;
    for(int j=0;j<3;j++){
        float layer=float(j);
        vec2 cell=p*vec2(u[15],1.)*(24.+layer*20.)+vec2(.4,-1.)*u[0]*(.4+layer*.4);
        vec2 id=floor(cell);
        float seed=hash(id);
        float d=length(fract(cell)-.15-.7*vec2(hash(id+4.),hash(id+8.)));
        amount+=step(seed,count/60000.)*sin(fract(seed+u[0]/life)*3.14159)*exp(-d*33.);
    }
    return vec3(.65,.9,1.)*amount*3.;
}
// Integer addressing throughout. One texel is one simulation cell.
vec3 pixelStage(){
    ivec2 size=textureSize(scene,0);
    ivec2 pos=ivec2(gl_FragCoord.xy);
    pos.y=size.y-1-pos.y;
    ivec2 cell=ivec2(u[90],u[91]);
    ivec2 q=pos/cell*cell+ivec2(u[92],u[93]);
    q=((q%size)+size)%size;
    q.y=size.y-1-q.y;
    vec3 x=texelFetch(scene,q,0).rgb;
    vec3 y=vec3(dot(x,vec3(u[81],u[82],u[83])),
                dot(x,vec3(u[84],u[85],u[86])),
                dot(x,vec3(u[87],u[88],u[89])))*u[79]+u[80];
    if(u[127]>.5)y=step(vec3(u[95]),y);
    if(u[94]>=2.)y=round(y*(u[94]-1.))/(u[94]-1.);
    if(distance(vec2(pos),vec2(u[96],u[97]))<=u[98])y=vec3(u[99],u[100],u[101]);
    return y;
}
vec3 cellValue(ivec2 p){
    ivec2 size=textureSize(scene,0);
    if(u[115]<.5)p=clamp(p,ivec2(0),size-1);
    else if(u[115]<1.5)p=((p%size)+size)%size;
    else if(any(lessThan(p,ivec2(0)))||any(greaterThanEqual(p,size)))return vec3(0.);
    vec3 x=texelFetch(scene,p,0).rgb;
    if(u[123]>.5)x=mix(x,texelFetch(neighbors,p,0).rgb,u[103]);
    return x;
}
vec3 neighborhood(){
    ivec2 pos=ivec2(gl_FragCoord.xy);
    if(u[121]>.5){
        if(u[123]>.5)return texelFetch(neighbors,pos,0).rgb;
        return texelFetch(scene,pos,0).rgb;
    }
    vec3 center=cellValue(pos),sum=vec3(0.);
    int live=0;
    for(int k=0;k<9;k++){
        ivec2 delta=ivec2(k%3-1,1-k/3)*ivec2(u[113],u[114]);
        vec3 v=k==4?center:cellValue(pos+delta);
        sum+=v*u[104+k];
        if(k!=4 && luma(v)>=u[117])live++;
    }
    if(u[116]>.5){
        int mask=int(luma(center)>=u[117]?u[119]:u[118]);
        sum=vec3(float((mask>>live)&1));
    }
    vec3 y=mix(center,sum,u[102]);
    if(u[126]>.5)return clamp(y,0.,1.);
    return clamp(y,-65504.,65504.);
}
vec3 process(){
    if(stage==27)return pixelStage();
    if(stage==28)return neighborhood();
    if(stage<6)return vec3(u[16+stage]);
    if(stage==12){
        vec2 id=floor((gl_FragCoord.xy-vec2(.5))/u[48]);
        return vec3(hash(id+floor(u[0]*u[49])*vec2(31.,71.)));
    }
    if(stage==11 && u[50]<.5)return vec3(0.);
    if(stage==6)return grid(uv,vec2(u[7],u[40]));
    if(stage==7){
        // Displacement direction comes from the input field, never an oscillator baked into the mesh.
        vec2 v=vec2(luma(src(uv)),luma(src(fract(uv+vec2(.37,.23)))))-.5;
        return src(fract(uv+v*(.1+u[6])*.25*u[8]));
    }
    vec3 c=src(uv);
    if(stage==8){
        float h=luma(c);
        vec3 n=normalize(vec3(-dFdx(h)*45.,-dFdy(h)*45.,1.));
        float spec=pow(max(0.,dot(n,normalize(vec3(.4,.2,1.)))),mix(70.,2.,u[9]));
        vec3 albedo=mix(vec3(.02,.13,.29),vec3(.95,.71,.32),h);
        return (albedo*.72+c*.28)*(.3+.7*n.z)+mix(vec3(1.),albedo,u[10])*spec;
    }
    if(stage==9)return c+bloom(uv,u[12],u[11]);
    if(stage==10)return c+dust(uv,u[13],u[14]);

    vec2 p=uv-.5;
    float t=u[0];
    if(stage==13)return src(fract(uv+vec2(0.,u[51]*sin(24.*length(p)-6.283185*t*u[52]))));
    if(stage==14){
        vec3 total=c;
        float gain=1.,weight=1.;
        for(int i=1;i<int(round(u[53]));i++){
            p=abs(p*2.)-.5;
            gain*=u[54];
            total+=gain*src(fract(p+.5));
            weight+=gain;
        }
        return total/weight;
    }
    if(stage==15||stage==16){
        float a=stage==15?u[56]:u[57]*exp(-length(p)*3./u[58]);
        vec3 rotated=src(fract(mat2(cos(a),-sin(a),sin(a),cos(a))*p+.5));
        return mix(c,rotated,stage==15?u[55]:1.);
    }
    if(stage==17){
        vec3 flare=vec3(0.);
        for(int i=-8;i<=8;i++){
            vec3 b=src(uv+vec2(float(i)*u[60]/float(textureSize(scene,0).x),0.));
            flare+=b*max(0.,luma(b)-.58);
        }
        return c+flare*u[59]*.19;
    }
    if(stage==18)return src(fract(uv+vec2(u[61]*(hash(vec2(floor(uv.y*u[62]),floor(t*14.)))-.5),0.)));
    if(stage==19)return mix(c,sign(1.-c)*pow(abs(1.-c),vec3(u[64])),u[63]);
    if(stage==20 && u[41]>.5)return mix(c,texture(lastFrame,fract(p/u[66]+.5)).rgb,u[65]);
    if(stage==22 && u[42]>.5)return mix(c,texture(held,uv).rgb,u[70]);
    if(stage==20||stage==22)return c;
    if(stage==21)return src(fract(p/u[67]+vec2(.5+u[68],.5)));
    if(stage==23){
        vec2 axis=vec2(cos(u[72]),sin(u[72]));
        return src(fract(uv+sign(dot(p,axis))*u[71]*axis.yx));
    }
    if(stage==24)return c*(1.+u[74]*sin(6.283185*t*u[73]));
    if(stage==25)return src(fract(p*(1.+u[75]*pow(length(p)*1.414,u[76]))+.5));
    if(stage==26)return mix(c,vec3(u[78]),u[77]);
    vec3 voltage=src(fract(p/u[39]+.5))*u[38];
    if(u[43]>.5)voltage=.5+.5*voltage;
    return floor(clamp(voltage,0.,1.)*255.+.5)/255.;
}
void main(){color=vec4(process(),1.);}
