import bevy_pbr::render::{forward_io::VertexOutput,mesh_view_bindings::globals};
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> tint:vec4<f32>;
@fragment
fn fragment(v:VertexOutput)->@location(0) vec4<f32>{
    let uv=v.uv*2.-1.;
    let t=globals.time;
    let r=length(uv);
    let a=atan2(uv.y,uv.x);
    let f=sin(a*6.+r*12.-t*3.)*0.32+sin(a*3.-t*2.+r*7.)*0.68;
    let slice=sin(a*17.+t*3.)*0.015;
    let inner=r-0.69+0.052*f+slice;
    let thread=pow(max(0.,sin(22.*r+f*1.88-t*3.2)),10.);
    let fringe=pow(max(0.,sin(55.*r+f*6.-t*6.2)),16.);
    let seed=pow(max(0.,sin(a*47.-t*2.5)),5.);
    let arc=1.-smoothstep(0.02,0.027,abs(r-0.919));
    let radial=exp(-abs(inner)*7.);
    let l=radial*(0.33+0.43*f+thread*0.86+fringe*0.66)+arc*(0.59+seed*1.67)+exp(-abs(inner)*90.)*1.7;
    return vec4<f32>(tint.xyz*l+vec3<f32>(0.012,0.003,0.052),0.78+0.20*radial);
}
