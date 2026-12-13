import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{view,globals}, mesh_functions::get_local_from_world};
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> mark: array<vec4<f32>,3>;

fn rand2(p:vec2<f32>)->vec2<f32>{
    let a=fract(vec3<f32>(p.xyx)*vec3<f32>(0.1031,0.1030,0.0973));
    let b=a+dot(a,a.yzx+33.33);
    return fract((b.xx+b.yz)*b.zy);
}
@fragment
fn fragment(v:VertexOutput)->@location(0) vec4<f32>{
    var p=v.world_position.xyz;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    p=(get_local_from_world(v.instance_index)*v.world_position).xyz;
    let damage=mark[0];
    let local=p-mark[1].xyz;
    let r=min(length(local),length(p-mark[2].xyz)*1.2)/mark[1].w;
    let q=(p.xy+vec2<f32>(0.41,-0.67)*p.z)*6.8;
    let tile=floor(q);
    var nearest=4.;
    var next=4.;
    var id=0.;
    for(var x=-1;x<=1;x++) {
        for(var y=-1;y<=1;y++) {
            let cell=tile+vec2<f32>(f32(x),f32(y));
            let pt=rand2(cell);
            let delta=cell+0.13+pt*0.74-q;
            let d=dot(delta,delta);
            if(d<nearest) { next=nearest;nearest=d;id=pt.x; }
            else { next=min(next,d); }
        }
    }
    let edge=sqrt(next)-sqrt(nearest);
    let rim=pow(1.-abs(dot(v.world_normal,normalize(view.world_position-v.world_position.xyz))),2.);
    let pulse=0.78+0.22*sin(9.*globals.time+p.y*3.);
    let crack=1.-smoothstep(0.014*damage.w,0.05*damage.w,edge);
    let base=vec3<f32>(0.013,0.012,0.032)+vec3<f32>(0.08,0.17,0.36)*rim;
    let spread=1.-smoothstep(0.22,1.09,r);
    let burn=exp(-6.*r);
    let ring=exp(-abs(r-0.18)*21.);
    let energy=0.78*ring+burn+crack*(spread+0.13)*step(0.56-0.26*damage.w,id);
    return vec4<f32>(base+damage.xyz*pulse*energy,1.);
}
