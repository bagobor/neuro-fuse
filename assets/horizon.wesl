import bevy_pbr::render::{forward_io::VertexOutput,mesh_view_bindings::{view,globals}};
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> center:vec4<f32>;
fn seed(uv:vec2<f32>)->f32 {
    let a=fract(uv.xyx*vec3<f32>(0.1031,0.1030,0.0973));
    let b=a+dot(a,a.yzx+33.33);
    return fract((b.x+b.y)*b.z);
}
fn cloud(uv:vec2<f32>)->f32{
    let tile=floor(uv);
    let d=fract(uv);
    let v=d*d*(3.-2.*d);
    return mix(mix(seed(tile),seed(tile+vec2<f32>(1.,0.)),v.x),mix(seed(tile+vec2<f32>(0.,1.)),seed(tile+1.),v.x),v.y);
}
fn fbm(uv:vec2<f32>)->f32{
    return 0.5*cloud(uv)+0.26*cloud(uv*2.13)+0.15*cloud(uv*4.56)+0.09*cloud(uv*9.22);
}
fn glimmer(p:vec2<f32>,t:f32)->f32 {
    let a=p*vec2<f32>(52.,49.);
    let id=seed(floor(a));
    return step(0.884,id)*(0.62+0.38*sin(t*1.71+id*123.7))*exp(-length(fract(a)-0.5)*23.);
}
fn gallery(d:vec3<f32>,t:f32)->vec3<f32>{
    let q=d.xy/max(0.02,-d.z);
    let uv=q-vec2<f32>(0.28,0.038);
    let r=length(uv);
    let a=atan2(uv.y,uv.x);
    let haze=fbm(q*vec2<f32>(5.,7.)+vec2<f32>(-t*0.032,-t*0.04));
    let bloom=exp(-r*3.6);
    var col=vec3<f32>(0.0014,0.0026,0.010)+vec3<f32>(0.122,0.052,0.32)*bloom*(haze*1.85);
    col+=vec3<f32>(0.035,0.11,0.16)*haze*exp(-length(q+vec2<f32>(0.36,0.45))*5.);
    col+=vec3<f32>(0.66,0.35,1.)*(glimmer(q+vec2<f32>(t*0.001,-t*0.012),t)+glimmer(q*0.61+vec2<f32>(0.,-t*0.009),t));
    let arc=exp(-abs(r-0.267)*1247.)*0.28+exp(-abs(r-0.243)*1300.)*0.085;
    let marks=step(0.7,fract(a*25.464+t*0.23))*step(0.24,fract(a*0.95493+t*0.024));
    let ticks=marks*step(abs(r-0.258),0.0036)*0.54;
    col+=vec3<f32>(0.47,0.24,1.)*(arc+ticks);
    let horizontal=exp(-abs(uv.y)*360.)*exp(-r*3.8);
    return col+vec3<f32>(0.043,0.026,0.19)*horizontal;
}

fn sunset(d:vec3<f32>,t:f32)->vec3<f32>{
    let x=d.x;
    let y=max(0.,d.y);
    let h=clamp(y*1.8,0.,1.);
    let sun=length(vec2<f32>(x+0.39,y-0.10));
    var sky=mix(vec3<f32>(1.36,0.386,0.13),vec3<f32>(0.32,0.09,0.23),smoothstep(0.,0.28,y));
    sky=mix(sky,vec3<f32>(0.041,0.082,0.22),h);
    let front=fbm(vec2<f32>(x*3.5+t*0.016,y*19.+7.));
    let wisps=fbm(vec2<f32>(x*7.-t*0.015,y*48.));
    sky=mix(sky,vec3<f32>(0.245,0.073,0.144),smoothstep(0.46,0.69,front)*smoothstep(0.02,0.18,y));
    sky+=vec3<f32>(1.55,0.43,0.22)*smoothstep(0.52,0.69,wisps)*exp(-y*6.);
    sky+=vec3<f32>(1.7,0.54,0.087)*exp(-sun*5.);
    sky+=vec3<f32>(5.,3.5,1.39)*(1.-smoothstep(0.069,0.0705,sun));
    let mountain=0.048*fbm(vec2<f32>(x*12.,0.332))+0.21*pow(max(x,0.),2.);
    let ledge=0.018*fbm(vec2<f32>(x*32.,10.))+0.067*max(x-0.13,0.);
    sky=mix(sky,vec3<f32>(0.51,0.16,0.19),1.-smoothstep(mountain,mountain+0.001,y));
    sky=mix(sky,vec3<f32>(0.14,0.058,0.115),1.-smoothstep(ledge,ledge+0.001,y));
    if(d.y<0.){return vec3<f32>(0.77,0.255,0.12);}
    return sky;
}
fn water(p:vec3<f32>,d:vec3<f32>,t:f32)->vec3<f32>{
    let q=p.xz;
    let ripple=fbm(q*vec2<f32>(1.06,6.9)+vec2<f32>(0.,-t*1.08));
    let grain=cloud(q*vec2<f32>(21.,72.)-vec2<f32>(0.,t*4.7));
    let wave=0.28*sin(1.7*q.y+0.6*q.x-t*0.83)+0.66*ripple+0.06*grain;
    let shore=q.y+1.6+0.35*sin(q.x*0.81+t*0.29)+1.42*sin(t*0.72)+ripple*0.41;
    let foam=exp(-abs(shore)*11.)+0.45*exp(-abs(shore+0.22)*8.);
    let salt=smoothstep(0.1,0.45,-shore);
    let n=(wave-0.41)*(0.022+0.18*salt);
    let r=normalize(vec3<f32>(d.x+n*0.55,-d.y+n,d.z));
    let scatter=exp(-abs(r.x+0.39)*7.)*exp(-abs(r.y-0.1)*4.);
    let sunpath=exp(-abs(r.x+0.39+0.132*(grain-0.5))*14.);
    let light=sunpath*(0.29+step(0.46,0.81*ripple+0.19*grain)*3.5);
    var sea=mix(vec3<f32>(0.028,0.063,0.123),vec3<f32>(0.75,0.21,0.136),0.27+0.6*ripple);
    sea+=vec3<f32>(1.4,0.54,0.158)*scatter+vec3<f32>(1.28,0.63,0.124)*light;
    let sand=vec3<f32>(0.16,0.064,0.081)*(0.6+0.4*grain)+vec3<f32>(0.21,0.096,0.104)*ripple;
    var col=mix(sand,sea,0.31+0.69*salt);
    col+=vec3<f32>(1.26,0.76,0.53)*foam*(0.47+grain);
    col+=vec3<f32>(0.88,0.37,0.14)*smoothstep(0.695,0.79,wave)*salt;
    // The low sun throws long shadows towards the camera.
    for(var i=0;i<2;i+=1){
        let origin=vec2<f32>(select(-0.39,0.405,i==1),0.);
        let shift=q-origin;
        let shadow=abs(shift.x-shift.y*0.39+0.073*(grain-0.5));
        let width=0.176+0.024*shift.y;
        let trough=1.-smoothstep(width,width+0.14,shadow);
        let feet=exp(-dot(shift,shift)*6.);
        col*=1.-0.73*max(feet,trough*smoothstep(-0.18,0.33,shift.y));
    }
    return mix(col,vec3<f32>(0.85,0.286,0.165),smoothstep(42.,91.,length(q)));
}

@fragment
fn fragment(v:VertexOutput)->@location(0) vec4<f32>{
    let p=v.world_position.xyz-center.xyz;
    let d=normalize(v.world_position.xyz-view.world_position);
    if(center.y<600.){return vec4<f32>(gallery(d,globals.time),1.);}
    let t=center.w;
    if(abs(p.y)<0.01 && abs(p.z)<94.){return vec4<f32>(water(p,d,t),1.);}
    return vec4<f32>(sunset(d,t),1.);
}
