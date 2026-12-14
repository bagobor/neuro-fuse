import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{view,globals}};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> scene: array<vec4<f32>,32>;

fn hash(p: vec2<f32>) -> f32 {
    var v = fract(vec3<f32>(p.xyx)*vec3<f32>(0.1031,0.1030,0.0973));
    v += dot(v,v.yzx+33.33);
    return fract((v.x+v.y)*v.z);
}
fn noise(p:vec2<f32>) -> f32 {
    let i=floor(p);
    let f=fract(p);
    let u=f*f*(3.0-2.0*f);
    return mix(mix(hash(i),hash(i+vec2<f32>(1.,0.)),u.x),
        mix(hash(i+vec2<f32>(0.,1.)),hash(i+1.),u.x),u.y);
}
fn mist(p:vec2<f32>)->f32 {
    return 0.5*noise(p)+0.27*noise(p*2.13)+0.15*noise(p*4.27)+0.08*noise(p*8.57);
}
fn stroke(d:f32,w:f32,aa:f32)->f32 {
    return 1.-smoothstep(w,w+aa,abs(d));
}

// A torn aperture suspended beyond the north end of the deck.
fn eclipse(p:vec2<f32>,t:f32)->vec3<f32> {
    let glitch=hash(vec2<f32>(floor(p.y*43.),floor(t*12.)));
    let v=p+vec2<f32>(step(0.962,glitch)*0.085*(glitch-0.979)*50.,0.);
    let a=atan2(v.y,v.x)/6.283185+0.5;
    let r=length(v);
    let fleck=noise(vec2<f32>(a*240.,r*12.-t*1.3));
    let flux=mist(vec2<f32>(a*40.+t*0.45,r*7.-t*0.5));
    let dist=abs(r-1.+0.065*(flux-0.5));
    let red=vec3<f32>(1.,0.005,0.028);
    var light=red*(0.85*exp(-dist*3.7)+0.2*exp(-dist*1.6))*(flux+0.2);
    light+=red*pow(max(0.,flux+fleck*0.42),4.)*2.8*exp(-dist*6.);
    light+=vec3<f32>(5.,0.13,0.16)*(stroke(dist,0.008,0.013)+0.33*exp(-dist*28.));
    let dial=fract(a*120.+t*0.8);
    light+=red*3.5*stroke(r-1.16,0.017,0.006)*step(0.67,dial);
    light+=red*1.8*stroke(r-1.24,0.001,0.006)*step(0.36,fract(7.*a-t*0.048));
    light+=red*5.*stroke(r-0.897,0.006,0.004)*step(0.3,fract(3.*a+t*0.038));
    light+=red*1.4*stroke(r-0.86,0.002,0.003);
    light+=red*0.53*stroke(r-1.52,0.001,0.004);
    let ray=step(0.81,hash(vec2<f32>(floor(a*620.),20.)));
    light+=red*ray*0.32*exp(-dist*3.8)*step(1.,r)*step(0.18,fract(a*620.));
    // A vertical filament dissolves into the void.
    let slit=abs(v.x)+0.12*v.y*v.y;
    light+=red*0.78*exp(-slit*12.)+vec3<f32>(6.,0.24,0.21)*exp(-slit*108.);
    light+=red*1.3*exp(-abs(v.y)*195.-abs(v.x)*2.7);
    return light;
}
// The red sun closes over the aperture during Neural Collapse.
fn corona(p:vec2<f32>,t:f32,sky_light:vec3<f32>)->vec3<f32>{
    let angle=atan2(p.y,p.x)/6.283185+0.5;
    let r=length(p);
    let turbulence=mist(vec2<f32>(angle*41.-t*0.92,r*4.5-t*1.85));
    let strand=noise(vec2<f32>(angle*367.+t*1.3,r*11.-t*4.));
    let rim=abs(r-1.+0.052*(turbulence-0.5));
    let eruption=exp(-rim*(7.+8.*strand))*turbulence;
    let crimson=vec3<f32>(1.,0.002,0.031);
    let violet=vec3<f32>(0.34,0.006,1.);
    let umbra=vec3<f32>(0.0025,0.0003,0.004);
    var c=mix(umbra,sky_light,smoothstep(0.95,1.03,r));
    c+=crimson*(5.7*eruption+0.83*exp(-rim*2.27)*smoothstep(0.72,1.02,r));
    c+=vec3<f32>(9.2,0.23,0.43)*exp(-rim*115.);
    let cut=step(0.21,fract(12.*angle-t*0.31));
    c+=violet*(1.2+strand)*stroke(r-1.208,0.002,0.009)*cut;
    let shards=step(0.66,strand)*step(0.39,turbulence);
    c+=crimson*2.5*shards*exp(-abs(r-1.2)*3.6)*step(1.,r);
    return c;
}

fn sky(d:vec3<f32>, origin:vec3<f32>,t:f32)->vec3<f32>{
    let q=d.xz/(0.18+abs(d.y));
    let n=mist(q*2.1+vec2<f32>(0.,t*0.026));
    let haze=exp(-abs(d.y)*2.8);
    var col=mix(vec3<f32>(0.004,0.002,0.018),vec3<f32>(0.065,0.055,0.245),haze*n*1.36);
    col+=vec3<f32>(0.03,0.21,0.46)*haze*haze*(0.4+n);
    let p=origin.xy+d.xy*(29.+origin.z)/max(0.001,-d.z);
    let portal=(p-vec2<f32>(0.,8.6))/7.65;
    if(d.z < -0.15 && scene[12].x!=2.) {
        let r=length(portal);
        col=mix(col,vec3<f32>(0.14,0.004,0.065)*(n+0.23),exp(-r*r*0.17));
        col=col*smoothstep(0.82,1.,r)+eclipse(portal,t);
    }
    let stars=hash(floor(q*157.));
    if(scene[12].x==3.) {
        col=vec3<f32>(0.36,0.016,0.045)*pow(n,1.4)*haze+vec3<f32>(0.072,0.008,0.065);
        col+=vec3<f32>(0.34,0.014,0.001)*exp(-abs(d.y)*6.);
        if (d.z < -0.15){col+=eclipse(portal*0.72,t);}
    }
    if(scene[12].x==2.){col=vec3<f32>(0.009,0.19,0.116)*(haze+n);}
    let phase=scene[31].x;
    if(phase>0.){
        let clock=scene[31].y;
        let ash=mist(q*3.15+vec2<f32>(clock*0.07,-clock*0.12));
        let cloud=vec3<f32>(0.102,0.001,0.233)*(0.24+ash*ash*2.9);
        var night=cloud+vec3<f32>(0.76,0.003,0.057)*haze*(0.08+n*n);
        if(d.z < -0.15){
            let scale=select(1.01,0.68,scene[12].x==3.);
            night=corona(portal*scale*(1.16-0.22*phase),clock,night);
        }
        col=mix(col,night,smoothstep(0.,1.,phase));
    }
    return col+vec3<f32>(0.55,0.72,1.)*step(0.9994,stars)*smoothstep(0.08,0.45,d.y);
}

fn feet(p:vec2<f32>,pair:vec4<f32>,size:f32)->f32{
    let a=p-pair.xy;
    let b=p-pair.zw;
    return exp(-min(dot(a,a),dot(b,b))*size);
}
// The gap between the two nearest crystal seeds vanishes on a fracture.
fn fracture(uv:vec2<f32>,aa:f32,t:f32)->vec3<f32>{
    let q=uv*0.56+vec2<f32>(noise(uv*1.9),noise(uv*1.45+4.))*0.23;
    let tile=floor(q);
    let offset=fract(q);
    var a=8.;
    var b=8.;
    for(var j=-1;j<=1;j+=1){
        for(var i=-1;i<=1;i+=1){
            let k=vec2<f32>(f32(i),f32(j));
            let h=hash(tile+k);
            let point=k+0.16+0.68*vec2<f32>(h,fract(h*23.7))-offset;
            let r=dot(point,point);
            b=min(b,max(a,r));
            a=min(a,r);
        }
    }
    let edge=sqrt(b)-sqrt(a);
    let pressure=noise(uv*0.93+vec2<f32>(0.21*t,-t*0.45));
    let width=0.003+0.009*pressure;
    let pulse=0.5+0.5*sin(2.4*length(uv)-t*4.+pressure*5.);
    let hot=stroke(edge,width,aa*0.81)*min(1.,0.017/aa);
    let haze=0.27*exp(-edge*13.);
    let tint=mix(vec3<f32>(1.,0.002,0.032),vec3<f32>(0.76,0.002,0.63),pulse);
    return tint*(hot*2.95+haze)*(0.18+pressure*pressure*1.4)*(0.64+0.46*pulse);
}

// Wet etched tiles. Project the aperture and the light pillars onto the wet film.
fn deck(p:vec3<f32>,d:vec3<f32>,t:f32)->vec3<f32> {
    let xz=p.xz;
    let panel=fract(xz*0.5);
    let near_edge=min(panel,1.-panel)*2.;
    let seam=min(near_edge.x,near_edge.y);
    let aa=clamp(length(fwidth(xz))*0.49,0.002,0.085);
    let tile=hash(floor(xz*0.5));
    let ripple=noise(xz*vec2<f32>(7.,57.));
    let water=mist(xz*vec2<f32>(2.,5.));
    let grain=hash(floor(xz*260.));
    let wet=smoothstep(0.27,0.73,water+0.23*(ripple-0.5));
    let gloss=0.34+0.68*wet+0.22*grain;
    let bend=(0.56*ripple+0.44*water-0.5)*(1.-0.51*wet);
    var refl=normalize(vec3<f32>(d.x+bend*0.13,-d.y+bend*0.19,d.z));
    var col=vec3<f32>(0.009,0.018,0.043)*(0.37+tile*0.65+0.42*grain);
    var cyan=vec3<f32>(0.018,0.65,1.);
    var red=vec3<f32>(1.,0.012,0.084);
    if(scene[12].x==2.) { cyan=vec3<f32>(0.006,0.84,0.44); red=vec3<f32>(0.046,1.,0.46); }
    if(scene[12].x==3.) { cyan=vec3<f32>(1.,0.074,0.019); red=vec3<f32>(1.,0.13,0.02); }
    let phase=scene[31].x;
    cyan=mix(cyan,vec3<f32>(0.68,0.003,0.39),phase);
    red=mix(red,vec3<f32>(1.,0.003,0.028),phase);
    if (scene[0].w>0.5) {
        let wave=scene[12].x;
        let girder=fract(xz/8.+0.5)-0.5;
        let grout=min(abs(girder.x),abs(girder.y))*8.;
        var base=vec3<f32>(0.11,0.063,0.25);
        var accent=vec3<f32>(1.,0.01,0.41);
        if(wave==2.){base=vec3<f32>(0.016,0.195,0.165);accent=vec3<f32>(0.39,0.95,0.22);}
        if(wave==3.){base=vec3<f32>(0.22,0.046,0.1);accent=vec3<f32>(1.,0.46,0.035);}
        let haze=pow(1.-max(0.,-d.y),2.6);
        let stripe=noise(vec2<f32>(atan2(refl.x,refl.z)*32.,t*0.05));
        let pool=0.21+0.80*wet;
        let frost=exp(-abs(refl.x+0.31+0.14*bend)*10.);
        let glass=exp(-abs(refl.x-0.33+bend*0.12)*7.);
        col+=base*(0.36+2.07*haze*stripe)*gloss;
        col+=(accent*glass+cyan*frost)*haze*pool*0.43;
        col+=cyan*0.27*(stroke(grout-0.12,0.015,aa)+stroke(grout,0.023,aa))*step(0.7,hash(floor(xz*0.5)));
        col*=1.-0.8*stroke(seam,0.009,aa);
        col+=base*0.43*stroke(seam-0.028,0.002,aa);
        // Keep the paving fixed in world space as the player passes from block to block.
        if(wave==1.){
            let grid=abs(fract((xz+vec2<f32>(3.5,8.))/16.)-0.5)*16.;
            let rail=min(grid.x,grid.y);
            let dash=step(0.4,fract((xz.x+xz.y)*0.29));
            col+=cyan*0.38*(stroke(rail,0.043,aa)+stroke(rail-0.21,0.022,aa));
            col+=accent*dash*(stroke(rail-0.48,0.052,aa)+0.14*exp(-rail*1.24));
        }else if(wave==2.){
            let algae=mist(xz*0.95+vec2<f32>(-t*0.18,t*0.073));
            let bend_x=xz.x+2.6*sin(xz.y*0.106)+1.29*sin(xz.y*0.247);
            let channel=abs(fract(bend_x/12.)-0.5)*12.;
            let current=0.46+0.38*sin(xz.y*1.8+algae*4.+t*2.8);
            col+=cyan*0.22*exp(-abs(algae-0.5)*55.)*wet;
            col+=cyan*(0.38*stroke(channel-1.2,0.041,aa)+current*wet*exp(-channel*0.98));
            col+=accent*0.26*stroke(channel-1.43,0.024,aa);
        }else{
            let gap=abs(2.*mist(xz*0.62)-1.);
            let nave=vec2<f32>(xz.x*0.14,xz.y*0.08);
            let stone=abs(fract(vec2<f32>(nave.x+nave.y,nave.x-nave.y))-0.5);
            let inset=min(stone.x,stone.y)*6.;
            col+=accent*0.81*exp(-gap*52.)*wet;
            col+=base*0.82*stroke(inset-0.14,0.03,aa);
            col+=cyan*(0.26*stroke(inset,0.038,aa)+0.6*stroke(length(stone)*6.,0.18,aa));
        }
        let fog=1.-exp(-pow(length(xz-view.world_position.xz)*0.0058,2.));
        col=mix(col,base*0.68,fog);
    }else{
    if (refl.z < -0.16) {
        let u=(p.xy+refl.xy*(29.+p.z)/(-refl.z)-vec2<f32>(0.,8.6))/7.65;
        let dist=abs(length(u)-1.);
        col+=red*(0.33*exp(-dist*2.6)+1.5*exp(-dist*22.)+0.7*exp(-abs(u.x)*9.-u.y*u.y))*gloss;
    }
    for(var i=0;i<6;i+=1) {
        let center=scene[i].xy;
        if(scene[i].z<0.1){continue;}
        let delta=center-xz;
        let len=length(delta);
        let ray=dot(refl.xz,delta);
        let gap=abs(delta.x*refl.z-delta.y*refl.x);
        let dye=mix(cyan,vec3<f32>(0.16,0.025,0.63),0.32);
        let reflection=exp(-abs(gap-1.12)*2.93)*smoothstep(0.,2.,ray)*exp(-len*0.088);
        col+=dye*(1.55*reflection*gloss+0.54*exp(-len*0.35));
        col*=smoothstep(1.1,1.9,max(abs(delta.x),abs(delta.y)));
    }
    let edge=min(18.-abs(xz.x),18.-abs(xz.y));
    col+=cyan*0.46*exp(-abs(edge)*0.9);
    col+=vec3<f32>(0.028,0.009,0.075)*gloss;
    col*=1.-0.8*stroke(seam,0.008,aa);
    col+=vec3<f32>(0.042,0.083,0.11)*stroke(seam-0.023,0.001,aa)*min(1.,0.006/aa);
    let screws=length(near_edge-0.085);
    col*=1.-0.83*stroke(screws,0.019,aa);
    let inset=stroke(seam-0.13,0.003,aa)*step(0.61,tile);
    col*=1.-0.52*inset;
    let lane=abs(xz.x);
    if(scene[12].x==1.){
    let strip=stroke(lane-4.14,0.015,aa);
    col+=cyan*(strip*step(0.11,fract(p.z*0.25))*1.98+0.096*exp(-abs(lane-4.14)*4.));
    col+=cyan*stroke(lane-4.34,0.06,aa)*step(0.78,fract(xz.y*4.))*0.39;
    }
    if(scene[12].x==2.){
        let rotor=vec2<f32>(cos(scene[12].y),sin(scene[12].y));
        let beam=abs(rotor.x*xz.y-rotor.y*xz.x);
        let dist=length(xz);
        let path=abs(length(xz-vec2<f32>(-9.,-6.))-3.38);
        col+=vec3<f32>(1.,0.36,0.01)*exp(-path*2.);
        col+=0.4*cyan*stroke(dist-16.8,0.04,aa);
        col+=0.19*cyan*step(0.4,fract(atan2(p.z,p.x)*24.44))*stroke(dist-16.2,0.23,aa);
        if (scene[12].z<0.5 && dot(rotor,xz)>0. && dist<17.15) {
            col+=vec3<f32>(1.,0.006,0.009)*(1.46*exp(-4.1*beam)+0.22*exp(-beam))*gloss;
        }
    }
    if(scene[12].x==3.){
        let theta=atan2(p.z,p.x);
        let distance=length(xz);
        let gap=abs(2.*mist(xz*0.42)-1.);
        col*=vec3<f32>(0.49,0.26,0.34);
        col+=vec3<f32>(1.35,0.06,0.001)*exp(-gap*44.)*smoothstep(3.,21.,distance);
        let rune=vec3<f32>(1.,0.18,0.027);
        col+=rune*step(0.79,fract(theta*19.1))*stroke(distance-9.9,0.43,aa)*0.46;
        col+=rune*stroke(distance-10.45,0.028,aa);
        col+=rune*step(0.07,fract(theta*2.546))*stroke(distance-9.33,0.05,aa);
        if(scene[12].w>0.5){col+=vec3<f32>(0.4,0.01,0.64)*exp(-abs(distance-8.-sin(t*4.))*3.);}
    }
    col+=cyan*stroke(edge-0.32,0.04,aa)*2.4;
    let ring=length(xz);
    col+=red*(0.88*stroke(ring-3.62,0.021,aa)+0.31*stroke(ring-3.86,0.034,aa)*step(0.65,fract(atan2(p.z,p.x)*15.28)));
    }
    if(phase>0.){
        let radius=length(xz-scene[31].zw);
        let spread=phase*54.-radius+2.*water;
        let advance=smoothstep(0.,3.,spread)*smoothstep(0.,0.25,phase);
        let rupture=fracture(xz,aa,scene[31].y);
        let front=exp(-abs(spread-1.8)*1.75)*phase*(1.-phase);
        let crust=col*vec3<f32>(0.57,0.23,0.54)+vec3<f32>(0.06,0.001,0.042)*wet;
        col=mix(col,crust+rupture,advance)+vec3<f32>(2.5,0.01,0.51)*front;
    }
    for (var i=6;i<12;i+=1) {
        let body=scene[i];
        if(body.z<0.001){continue;}
        let data=scene[i+19];
        let diff=xz-body.xy;
        let dist=dot(diff,diff);
        if(dist<12.){
            var contact=0.;
            if(data.y!=3.){contact=feet(xz,scene[i+7],select(17.,6.,data.y==4.));}
            if(data.y==2.){contact+=feet(xz,scene[i+13],32.);}
            col*=1.-body.z*min(1.,0.74*exp(-dist*body.w)+0.88*contact);
        }
        // Project the luminous core into the wet film, with distortion from the surface.
        let delta=refl.y*diff+refl.xz*data.x;
        let size=0.16+0.22*refl.y+0.17*abs(bend);
        let glow=exp(-dot(delta,delta)/(size*size))*gloss;
        let hue=select(vec3<f32>(1.,0.013,0.043),vec3<f32>(0.95,0.58,0.012),data.y==2.);
        col+=hue*glow*(0.31+0.57*data.w+data.z*2.7);
    }
    return col*0.8;
}
@fragment
fn fragment(v:VertexOutput)->@location(0) vec4<f32>{
    let p=v.world_position.xyz;
    let dir=normalize(p-view.world_position);
    if (scene[0].w<0.5 && max(max(abs(p.x),abs(p.z)),abs(p.y))>80.) {
        return vec4<f32>(sky(dir,view.world_position,globals.time),1.);
    }
    return vec4<f32>(deck(p,dir,globals.time),1.);
}
