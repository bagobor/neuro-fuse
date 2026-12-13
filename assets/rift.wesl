import bevy_pbr::render::{forward_io::VertexOutput,mesh_view_bindings::{globals,view}};
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> phase:vec4<f32>;
fn static_bit(p:vec3<f32>)->f32{
    let q=fract(p*vec3<f32>(0.1031,0.103,0.0973));
    let k=q+dot(q,q.zyx+33.33);
    return fract((k.x+k.y)*k.z);
}
@fragment
fn fragment(v:VertexOutput)->@location(0) vec4<f32>{
    let p=v.world_position.xyz;
    let h=(p.y-phase.x)/phase.y;
    let tier=static_bit(floor(p*vec3<f32>(4.,42.,4.)));
    let pix=static_bit(floor(p*17.));
    let scan=h+0.085*(tier-0.5)+0.21*(pix-0.5);
    let threshold=(phase.z*1.35-0.16-scan)*phase.w;
    if (threshold<0.){discard;}
    let edge=1.-smoothstep(0.,0.14,threshold);
    let fresnel=pow(1.-abs(dot(normalize(view.world_position-p),v.world_normal)),1.6);
    let light=select(vec3<f32>(1.,0.115,0.007),vec3<f32>(1.,0.008,0.113),phase.w>0.);
    let lines=step(0.71,fract(p.y*50.-globals.time*8.));
    let energy=0.05+5.1*edge+0.43*lines+1.65*fresnel+pow(pix,11.)*2.7;
    return vec4<f32>(light*energy+vec3<f32>(0.1,0.28,0.31)*edge,1.);
}
