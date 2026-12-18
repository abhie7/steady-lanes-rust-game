#version 100
precision highp float;
varying highp vec2 point;
uniform vec4 Bounds;
uniform vec4 Surface;
uniform vec4 Optics;
uniform vec4 Track;
uniform vec4 TrackColor;

float distanceToEdge(vec2 p,vec2 halfSize,float radius) {
    vec2 q=abs(p)-halfSize+radius;
    return length(max(q,0.0))+min(max(q.x,q.y),0.0)-radius;
}
void main(){
    vec2 p=point-Bounds.xy;
    vec2 halfSize=Bounds.zw*0.5;
    float r=Optics.x;
    float light=Optics.y;
    float pixel=Optics.z;
    float strength=Optics.w;
    float sdf=distanceToEdge(p,halfSize,r);
    float coverage=1.0-smoothstep(-pixel,pixel,sdf);
    float shade=distanceToEdge(p-vec2(0.0,1.9),halfSize,r);
    float shadow=(1.0-smoothstep(-0.5,5.0,shade))*mix(0.10,0.031,light);
    vec2 normal=p-clamp(p,r-halfSize,halfSize-r);
    normal/=max(0.001,length(normal));
    float bevel=1.0-smoothstep(0.0,min(7.5,r*0.6),-sdf);
    float rim=1.0-smoothstep(0.15,0.65+pixel,abs(sdf+0.68));
    float top=dot(normal,vec2(-0.58,-0.815));
    float shine=pow(max(0.0,top),5.0)+0.78*pow(max(0.0,-top),7.0);
    float v=p.y/halfSize.y;
    vec3 base=Surface.rgb;
    float alpha=Surface.a;
    if(Track.z>0.0){
        // Re-sample the switch track through the curved thumb without reading the screen.
        vec2 sampleAt=p*(0.89+0.31*bevel)+normal*bevel*1.7;
        float d=distanceToEdge(sampleAt-Track.xy,Track.zw*0.5,Track.w*0.5);
        float inside=1.0-smoothstep(-1.35,1.35,d);
        base=mix(base,TrackColor.rgb,inside*0.94);
        alpha=0.97;
    }
    float band=bevel*bevel;
    base+=strength*(0.035*(1.0-v)+0.105*band*top-0.036*bevel);
    base=mix(base,vec3(1.),strength*bevel*shine*0.40);
    vec3 edge=mix(base*0.68,vec3(1.),clamp(shine*1.6+0.22+top*0.12,0.0,1.0));
    // Catch the underlying green only at the outer lip of a switch.
    if(Track.z>0.0){
        edge=mix(edge,TrackColor.rgb,0.72*(1.0-shine));
    }
    base=mix(base,edge,rim*strength);
    alpha=mix(alpha,1.0,rim*strength);
    float a=alpha*coverage+shadow*(1.0-coverage);
    gl_FragColor=vec4(base*(alpha*coverage/max(0.001,a)),a);
}
