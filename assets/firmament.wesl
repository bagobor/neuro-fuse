import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::view};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> scene:vec4<f32>;

// Directions map onto a hemisphere, so turning through north never crosses a UV seam.
fn seed(p:vec2<f32>)->f32 {
    let a=fract(p.xyx*vec3<f32>(0.1031,0.1030,0.0973));
    let b=a+dot(a,a.yzx+33.33);
    return fract((b.x+b.y)*b.z);
}

fn field(p:vec2<f32>)->f32 {
    let a=floor(p);
    let u=fract(p);
    let s=u*u*(3.-2.*u);
    return mix(mix(seed(a),seed(a+vec2<f32>(1.,0.)),s.x),
               mix(seed(a+vec2<f32>(0.,1.)),seed(a+1.),s.x),s.y);
}

// Successive octaves rotate to keep the grain out of alignment.
fn turn(p:vec2<f32>)->vec2<f32> {
    return vec2<f32>(1.68*p.x-1.27*p.y,1.27*p.x+1.68*p.y)+18.71;
}
fn vapor(p:vec2<f32>)->f32 {
    let a=turn(p);
    let b=turn(a);
    let c=turn(b);
    return 0.515*field(p)+0.265*field(a)+0.136*field(b)+0.084*field(c);
}

fn glints(p:vec2<f32>,t:f32,density:f32)->vec3<f32> {
    let tile=floor(p);
    let id=seed(tile);
    let centre=0.2+0.6*fract(id*vec2<f32>(57.37,159.17));
    let u=abs(fract(p)-centre);
    let core=exp(-dot(u,u)*435.);
    let ray=exp(-min(u.x,u.y)*128.-max(u.x,u.y)*12.);
    let light=step(1.-density,id)*(0.81+0.19*sin(t*1.6+id*190.));
    let color=mix(vec3<f32>(0.22,0.47,1.),vec3<f32>(1.,0.78,0.71),fract(id*306.7));
    return color*light*(core*(0.39+2.65*fract(id*127.4))+step(0.992,id)*1.9*ray);
}

fn stars(uv:vec2<f32>,t:f32,vein:f32)->vec3<f32> {
    return glints(uv*47.1,t,0.115)+glints(uv*113.4+47.,-t,0.10+0.36*vein)*0.69;
}

// Curl the folds around a magnetic axis. The high frequencies remain vertical
// while the broad luminous edge shifts with the prevailing wind.
fn silk(d:vec3<f32>,t:f32)->vec3<f32> {
    let p=d.xz/max(0.15,length(d.xz));
    let arm=vec2<f32>(p.x*p.x-p.y*p.y,2.*p.y*p.x);
    let drift=vec2<f32>(t*0.055,t*0.013);
    let wind=field(arm*2.2+drift);
    let lean=0.27*sin(5.*d.y+wind*3.1+t*.08);
    let q=p*(4.7-0.51*d.y)+drift+vec2<f32>(wind,-wind)*0.49+lean;
    let fold=field(q);
    let base=0.137+0.13*wind+0.22*fold+0.085*arm.y+0.029*field(q*3.);
    let h=d.y-base;
    let silk=field(q*18.+drift*2.);
    let curtain=0.21+0.37*field(q*5.2)+0.24*silk+0.18*field(q*48.);
    let v=smoothstep(-0.023,0.032,h)*exp(-abs(h)*7.3);
    let arc=exp(-abs(h)*61.);
    let shadow=exp(-abs(h+0.063+0.04*wind)*53.);
    let tint=mix(vec3<f32>(0.012,0.78,0.94),vec3<f32>(0.39,0.043,1.),
                 smoothstep(0.,0.24,h));
    let glow=tint*(0.75*v*curtain*curtain+0.22*arc*curtain)+vec3<f32>(0.098,0.021,0.26)*shadow;
    return glow*(0.24+1.22*wind)*(1.-smoothstep(0.73,0.91,d.y));
}

// An orthographic projection onto the apparent disk keeps each limb circular.
fn disk_uv(d:vec3<f32>,axis:vec3<f32>,radius:f32)->vec2<f32>{
    let side=normalize(cross(axis,vec3<f32>(0.,1.,0.)));
    return vec2<f32>(dot(d,side),dot(d,cross(side,axis)))/radius;
}

fn lunar(sky:vec3<f32>,p:vec2<f32>)->vec3<f32> {
    let r=length(p);
    let h=sqrt(max(0.,1.-r*r));
    let q=p+vec2<f32>(0.14,-0.11)*h;
    let grain=vapor(q*4.3+43.8);
    let fine=vapor(q*24.+grain*1.3);
    let basins=smoothstep(0.39,0.68,grain*0.82+fine*0.18);
    let dust=0.7+0.56*fine;
    let sun=smoothstep(-1.,0.83,dot(p,vec2<f32>(-0.67,0.71))+0.36*h);
    let rock=mix(vec3<f32>(0.45,0.016,0.093),vec3<f32>(1.54,0.122,0.219),basins)*dust;
    let face=rock*(0.67+sun)+vec3<f32>(1.19,0.398,0.239)*sun*sun*dust;
    let rim=exp(-abs(r-1.)*64.);
    let haze=vec3<f32>(1.,0.039,0.16)*(0.37*exp(-abs(r-1.)*1.86)+0.41*exp(-abs(r-1.)*11.));
    return mix(face,sky+haze,smoothstep(0.992,1.011,r))
        +vec3<f32>(1.97,0.32,0.26)*rim;
}

fn twilight(d:vec3<f32>,uv:vec2<f32>,t:f32,mirror:f32)->vec3<f32>{
    let moon=normalize(vec3<f32>(0.34132,0.2474,-0.9068));
    let angle=distance(d,moon);
    let dusk=exp(-d.y*3.74);
    let night=vec3<f32>(0.004,0.003,0.032)+vec3<f32>(0.032,0.021,0.185)*dusk;
    let cloud_uv=d.xz/(0.23+d.y);
    let flow=vec2<f32>(0.026*t,-0.009*t);
    let mist=vapor(cloud_uv*1.72+flow);
    let pastel=vec3<f32>(0.069,0.015,0.219)*mist;
    var col=night+pastel*(0.29+0.73*dusk);
    col+=vec3<f32>(0.041,0.201,0.416)*exp(-d.y*14.);
    col+=vec3<f32>(0.56,0.042,0.171)*exp(-angle*4.72);
    col+=stars(uv,t,mist)*(1.-mirror)*smoothstep(0.06,0.34,d.y);
    col+=silk(d,t)*smoothstep(0.102,0.42,angle);
    if angle<0.78 {
        col=lunar(col,disk_uv(d,moon,0.139));
    }
    // A translucent lower deck crosses the planetary limb.
    let veil=vapor(cloud_uv*5.8+flow*2.+mist*0.8);
    let ink=0.64*mist+0.36*veil;
    let nimbus=smoothstep(0.493,0.683,ink)*exp(-1.27*d.y);
    let side=vec3<f32>(1.12,0.071,0.27)*exp(-angle*4.16);
    let lining=exp(-abs(ink-0.535)*61.)*(0.16+0.92*veil);
    col=mix(col,vec3<f32>(0.026,0.016,0.088)+side*0.37,nimbus*0.87);
    col+=(side+vec3<f32>(0.073,0.038,0.23))*lining*dusk;
    return col;
}

fn bubbles(p:vec2<f32>,t:f32)->vec3<f32>{
    let id=seed(floor(p));
    let v=fract(p)-0.23-0.54*fract(vec2<f32>(118.4,78.34)*id);
    let r=0.046+0.115*fract(id*27.);
    let edge=exp(-abs(length(v)-r)*93.);
    let light=exp(-length(v-vec2<f32>(-.64,.61)*r)*68.);
    let flash=0.72+0.28*sin(2.3*t+id*60.);
    return step(0.75,id)*flash*(vec3<f32>(0.085,0.5,0.37)*edge*(0.29+max(0.,v.y/r))
          +vec3<f32>(1.15,1.55,1.09)*light);
}

fn abyss(d:vec3<f32>,uv:vec2<f32>,t:f32,mirror:f32)->vec3<f32> {
    let sun=normalize(vec3<f32>(-0.36,0.69,-0.62));
    let caustic_uv=d.xz/(0.20+d.y);
    let current=vec2<f32>(t*0.034,t*0.062);
    let swell=vapor(caustic_uv*2.44+current);
    let depth=smoothstep(0.,0.81,d.y);
    let bias=0.5+0.5*dot(d,sun);
    var col=mix(vec3<f32>(0.001,0.014,0.045),vec3<f32>(0.006,0.31,0.181),
        (0.25+0.75*depth)*(0.39+swell)*bias);
    col+=vec3<f32>(0.011,0.134,0.153)*exp(-d.y*23.);
    // Follow each beam away from its source in the ceiling of water.
    let ray=caustic_uv-sun.xz/(0.20+sun.y);
    let radial=ray/max(0.007,length(ray));
    let angle=distance(sun,d);
    let pan=radial+vec2<f32>(0.025,-0.02)*swell;
    let slow=field(pan*5.7+current*.86);
    let raygrain=field(pan*33.6-current*1.29);
    let fine=field(pan*96.+current*1.8);
    let shaft=0.51*slow+0.32*raygrain+0.17*fine;
    let gold=vec3<f32>(1.,0.678,0.12);
    let volume=pow(shaft,4.08)*exp(-angle*1.63)*(0.24+swell);
    col+=gold*(3.1*volume+1.19*exp(-angle*8.93))*smoothstep(0.,0.34,d.y);
    let strata=caustic_uv*9.2+swell*1.92;
    let mottling=field(strata+current*1.81)+field(strata*1.2-current*.83)-1.;
    let ripple=exp(-abs(mottling)*18.)*smoothstep(.14,.89,d.y);
    col+=vec3<f32>(0.05,0.65,0.5)*ripple*(0.3+0.7*swell);
    let flow=vec2<f32>(atan2(d.x,-d.z+0.00001),asin(min(d.y,.99999)));
    let bubbles_uv=flow*vec2<f32>(8.91,9.3)+vec2<f32>(.13*sin(t*.71+flow.y*2.),-t*.24);
    let plume=field(vec2<f32>(flow.x*6.,swell*.36+t*.037));
    let shoal=glints(flow*33.7-vec2<f32>(.016*t,t*.67),t,.04+.28*plume);
    let particles=bubbles(bubbles_uv,t)*(.15+plume)+shoal*vec3<f32>(.82,1.13,.42);
    return col+particles*(1.-mirror)*smoothstep(.006,.13,d.y)*(1.-smoothstep(.66,.94,d.y));
}

fn singularity(sky:vec3<f32>,p:vec2<f32>,t:f32)->vec3<f32>{
    let q=vec2<f32>(.9689*p.x-.2474*p.y,.2474*p.x+.9689*p.y);
    let r=length(q);
    let radial=q/max(.002,r);
    let arm=field(radial*34.+t*.17);
    let flame=vapor(radial*14.+r*3.41-t*.65);
    let edge=abs(r-1.+.018*(flame-.5));
    let hot=vec3<f32>(1.,.119,.016);
    let incandescent=vec3<f32>(1.,.556,.129);
    var col=mix(vec3<f32>(.004,.0009,.011),sky,smoothstep(.987,1.017,r));
    let prominence=exp(-edge*(4.+arm*14.))*flame*flame;
    col+=hot*(6.4*prominence+1.76*exp(-edge*24.)+0.46*exp(-edge*2.4))*smoothstep(.84,1.02,r);
    col+=incandescent*(5.5*exp(-edge*103.)+.48*exp(-edge*14.));
    // The near side cuts through the umbra. The far side bends around it.
    let y=q.y+.119/(1.+q.x*q.x*.64);
    let near_side=length(vec2<f32>(q.x*.495,y*3.34));
    let radial_error=abs(near_side-1.);
    let front=1.-smoothstep(-.14,.19,y)*(1.-smoothstep(.87,1.12,r));
    let texture=field(vec2<f32>(near_side*17.-t*.23,q.x*1.34+t*.37));
    let hotlines=field(vec2<f32>(near_side*40.+t*.28,q.x*.87-t*.22));
    let stream=exp(-radial_error*4.75);
    let fibres=(.15+.63*texture+.27*hotlines)*stream;
    let threads=exp(-radial_error*61.)+.54*exp(-abs(near_side-1.169)*112.);
    col+=front*(hot*fibres*3.8+incandescent*(threads*1.36+fibres*texture*1.72));
    let lensed=abs(length(vec2<f32>(q.x*.71,q.y)) - 1.047);
    col+=incandescent*exp(-lensed*68.)*smoothstep(-.02,.7,q.y)*(.32+arm*.48);
    let centre=exp(-abs(y)*37.-q.x*q.x*.43);
    col+=vec3<f32>(1.03,.121,.034)*centre*smoothstep(.52,1.21,abs(q.x));
    return col;
}

fn embers(p:vec2<f32>,t:f32)->vec3<f32>{
    let id=seed(floor(p));
    let v=fract(p)-vec2<f32>(.51,.18+.62*fract(id*46.72));
    let x=v.x+.137*sin(id*83.+t);
    let line=exp(-abs(v.y)*79.-abs(x)*4.87);
    let flare=exp(-length(vec2<f32>(x*1.53,v.y))*42.);
    return step(.89,id)*vec3<f32>(1.67,.315,.113)*(line+2.1*flare);
}

fn inferno(d:vec3<f32>,uv:vec2<f32>,t:f32,mirror:f32)->vec3<f32>{
    let axis=normalize(vec3<f32>(-.225,.324,-.909));
    let angle=distance(d,axis);
    let steam=d.xz/(.26+d.y);
    let drift=vec2<f32>(t*.019,-t*.047);
    let billow=vapor(steam*1.68+drift);
    let fringe=vapor(steam*3.82+billow*1.54+drift*1.93);
    let bank=.64*billow+.36*fringe;
    let haze=exp(-d.y*3.83);
    let heat=vec3<f32>(1.19,.079,.003);
    let lilac=vec3<f32>(.118,.044,.247);
    let cloud=smoothstep(.385,.677,bank);
    let light=exp(-abs(bank-.472)*33.);
    let night=vec3<f32>(.005,.001,.026)+lilac*fringe*fringe;
    let horizon=heat*(.71+.36*fringe)+vec3<f32>(.56,.216,.018)*haze;
    var col=mix(night,horizon,haze);
    col+=stars(uv,t,billow)*vec3<f32>(1.3,.52,.8)*(1.-mirror)*smoothstep(.12,.47,d.y);
    let ash=vec3<f32>(.013,.001,.024)+lilac*billow*.37;
    col=mix(col,ash,min(1.,cloud*(.14+1.25*haze)));
    col+=(heat*.68+vec3<f32>(.459,.17,.012))*light*haze;
    col+=heat*exp(-angle*4.9)*.32;
    if dot(d,axis)>.25 {
        col=singularity(col,disk_uv(d,axis,.207),t);
    }
    let streak=vec2<f32>(uv.x*.913-uv.y*.407,uv.y*.913+uv.x*.407);
    col+=embers(streak*vec2<f32>(5.,27.)-vec2<f32>(.11*t,0.),t)*(1.-mirror);
    return col+heat*.25*exp(-d.y*25.);
}

// Fractures follow boundaries between irregular fragments of the sky.
fn splinter(uv:vec2<f32>)->vec2<f32> {
    let p=uv*6.84;
    let cell=floor(p);
    let local=fract(p);
    var first=4.;
    var second=4.;
    for (var j=-1;j<=1;j+=1) {
        for (var i=-1;i<=1;i+=1) {
            let k=vec2<f32>(f32(i),f32(j));
            let h=seed(cell+k);
            let v=k+.117+.766*vec2<f32>(h,fract(h*78.91))-local;
            let r=dot(v,v);
            second=min(second,max(first,r));
            first=min(first,r);
        }
    }
    return vec2<f32>(second-first,first);
}

// A projected wave field breaks up reflections without tracing the sky twice.
fn skybox(direction:vec3<f32>)->vec3<f32>{
    let t=scene.y;
    let phase=clamp(scene.z,0.,1.);
    let water=abs(direction.y);
    let mirror=select(0.,1.,direction.y<0.);
    let wave_coord=vec2<f32>(direction.x+direction.z*.337,log2(.137+water));
    var d=vec3<f32>(direction.x,water,direction.z);
    var facet=0.;
    if mirror>0. {
        let broad=field(wave_coord*vec2<f32>(12.,37.)+vec2<f32>(.21*t,-.72*t));
        let fine=field(wave_coord*vec2<f32>(73.,109.)-vec2<f32>(.16*t,1.09*t));
        let slope=(broad-.5)*.128+(fine-.5)*.069;
        let amount=smoothstep(.0,.17,water);
        d=normalize(d+amount*vec3<f32>((fine-.5)*.032,slope,(broad-.5)*.043));
        facet=broad*.69+fine*.31;
    }
    let uv=d.xz/(1.+d.y);
    var col=vec3<f32>(0.);
    if scene.x<1.5 { col=twilight(d,uv,t,mirror); }
    else if scene.x<2.5 { col=abyss(d,uv,t,mirror); }
    else { col=inferno(d,uv,t,mirror); }
    if mirror>0. {
        let sheen=exp(-water*2.64);
        col*=vec3<f32>(.66,.79,.92)*(.26+.55*sheen)*(.55+.87*facet);
        let glint=smoothstep(.61,.83,facet);
        col+=vec3<f32>(.042,.168,.239)*glint*sheen;
        if scene.x>1.5 && scene.x<2.5{
            let web=field(uv*21.+facet*.113+t*.123)-field(uv*14.7-t*.167);
            col+=vec3<f32>(.054,.64,.32)*exp(-abs(web)*31.)*smoothstep(.03,.36,water);
        }
    }
    if phase>.001 {
        let warp=field(uv*4.1+t*.021);
        let split=splinter(uv+.027*warp);
        let glow=exp(-split.x*93.);
        let flare=exp(-split.x*24.);
        let tint=mix(vec3<f32>(.303,.003,1.28),vec3<f32>(1.72,.002,.047),smoothstep(.24,.71,warp));
        let luma=dot(col,vec3<f32>(.431,.51,.189));
        let under=tint*(.021+.79*luma)+vec3<f32>(.177,.001,.032)*exp(-water*7.);
        col=mix(col,under,.83*phase)+phase*tint*(glow+flare*.19)*smoothstep(.37,.87,warp);
    }
    return max(col,vec3<f32>(0.));
}

@fragment
fn fragment(v:VertexOutput)->@location(0) vec4<f32> {
    let direction=normalize(v.world_position.xyz-view.world_position);
    return vec4<f32>(skybox(direction),1.);
}
