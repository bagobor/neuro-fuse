import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::view};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> scene:array<vec4<f32>,2>;

fn hash(q:vec2<f32>)->f32{
    let z=fract(q.xyx*vec3<f32>(0.1031,0.1030,0.0973));
    let r=z+dot(z,z.yzx+33.33);
    return fract((r.x+r.y)*r.z);
}

fn noise(q:vec2<f32>)->f32{
    let p=floor(q);
    let f=fract(q);
    let u=f*f*(3.-2.*f);
    return mix(mix(hash(p),hash(p+vec2<f32>(1.,0.)),u.x),
               mix(hash(p+vec2<f32>(0.,1.)),hash(p+1.),u.x),u.y);
}

fn mist(q:vec2<f32>)->f32{
    let m=mat2x2<f32>(vec2<f32>(1.72,1.23),vec2<f32>(-1.23,1.72));
    let p=m*q+17.;
    let r=m*p+8.;
    return .534*noise(q)+.257*noise(p)+.139*noise(r)+.07*noise(m*r);
}
fn edge(d:f32,r:f32,aa:f32)->f32{
    return 1.-smoothstep(r-aa,r+aa,abs(d));
}

// Wet glass stays attached to the carriage. A drop refracts the view
// in its belly and leaves a narrow, evaporating trail in its wake.
fn drops(glass:vec2<f32>,time:f32,fall:f32)->vec4<f32>{
    let lane=floor(glass.x);
    let speed=.38+.71*hash(vec2<f32>(lane,8.1));
    let p=vec2<f32>(glass.x,glass.y+time*fall*speed+hash(vec2<f32>(lane,0.))*31.);
    let id=hash(floor(p));
    let eta=fract(id*37.65);
    let rad=.029+.087*eta*eta;
    let k=fract(p)-vec2<f32>(.21+.58*fract(id*23.51),.24+.42*fract(id*72.42));
    let n=(k+vec2<f32>(.072*sin(lane+glass.y*3.)+.078*k.y,0.))/vec2<f32>(rad,rad*(.33+.06*eta));
    let r=length(n);
    let drop=edge(r,.89,.18);
    let trail=exp(-abs(n.x)*8.)*smoothstep(.25,1.,n.y)*exp(-k.y*6.)*fall;
    let wet=drop*(1.-.78*min(1.,r));
    let dotlight=exp(-length(n-vec2<f32>(.21,.47))*5.);
    let rim=exp(-abs(r-.85)*7.)*(.31+.41*clamp(-n.y,0.,1.));
    return vec4<f32>(n*wet*.105+vec2<f32>(.009*trail,0.),
                     dotlight+rim+.036*trail,drop*.48+trail*.08)*step(.27,id);
}

// A row of facades at a single depth. Narrow setbacks, antennae and
// irregular banks of windows retain their silhouette as the train turns.
fn towers(sky:vec3<f32>,q:vec2<f32>,layer:f32,side:f32)->vec3<f32>{
    let i=floor(q.x);
    let id=hash(vec2<f32>(i,layer));
    let n=fract(id*58.61);
    let x=fract(q.x)-.5;
    let w=.22+.27*n;
    let h=1.48*id*id-.26-layer*.44;
    let y=q.y-h;
    let aa=.008+layer*.031;
    let style=fract(id*26.12);
    var setback=.067*smoothstep(-.23,-.21,y)+.12*smoothstep(-.012,.008,y);
    if style<.53 {setback=.04*smoothstep(.03,.057,y);}
    if style<.27 {setback=.56*max(0.,y+.31);}
    let width=max(.012,w-setback);
    let footprint=edge(x,width,aa)*(1.-smoothstep(.105,.135,y));
    let pole=edge(x+.062,.007,.007)*step(.48,n);
    let rod=edge(x-.039,.019,.013)*step(.67,n);
    let aerial=(pole+rod)*(1.-smoothstep(.29,.32,y));
    let shape=max(footprint,aerial);
    let face=step(x,-.25*w+side*.087);
    let front=vec3<f32>(.012,.017,.071)+.027*vec3<f32>(n,.27*id,1.-n);
    let wall=front*(.34+.54*face)*(1.-.43*layer);
    let tint=mix(vec3<f32>(.059,.65,1.45),vec3<f32>(1.37,.033,.46),step(.51,fract(id*81.3)));
    let grid=vec2<f32>((x+w)*mix(18.,10.,layer),y*mix(11.,5.,layer))*(1.+.48*style);
    let pane=floor(grid);
    let uv=fract(grid);
    let floorLight=hash(vec2<f32>(i+79.*layer,pane.y));
    let office=hash(pane+id*47.);
    let lit=smoothstep(.34,.65,office*.64+floorLight*.36);
    let mullion=1.-smoothstep(.26,.51,abs(uv.x-.5));
    let bay=edge(uv.y-.5,.16,.124)*mix(mullion,.87+.13*mullion,step(.67,style));
    let light=mix(tint,vec3<f32>(1.32,.55,.14),step(.74,floorLight));
    let pattern=light*lit*(.024+.75*bay)*step(y,-.07);
    let sideTubing=exp(-abs(x-w*.66)*87.)*step(.37,n);
    let cap=edge(y+.205,.012,.013)*step(id,.78)+.51*edge(y+.113,.009,.006)*step(style,.41);
    let fins=step(.82,n)*.24*edge(fract((x+w)*19.)-.5,.13,.07)*step(y,-.24);
    let corner=.44*exp(-abs(x+.25*w-side*.087)*116.)*step(.63,style);
    let spire=length(vec2<f32>(x+.062,y-.313));
    var paint=wall+pattern*(.53+.42*face)+tint*(sideTubing+cap+fins+corner)*.61;
    let fog=vec3<f32>(.141,.058,.31)+vec3<f32>(.019,.095,.247)*exp(-abs(q.y+.22));
    paint=mix(paint,fog,.31*(1.-layer));
    return mix(sky,paint,shape)+vec3<f32>(2.91,.014,.064)*exp(-spire*83.)*step(.57,n);
}

fn night(s:vec2<f32>,ray:vec3<f32>,eye:vec3<f32>,track:f32,front:bool)->vec3<f32>{
    let moon=s-vec2<f32>(select(.63,.13,front),.145);
    let r=length(moon);
    let halo=exp(-r*5.8);
    let cloud=mist(s*vec2<f32>(5.,21.)+vec2<f32>(track*.00046,14.75));
    let nearHaze=exp(-abs(s.y+.05)*8.7);
    var sky=mix(vec3<f32>(.009,.006,.072),vec3<f32>(.17,.056,.43),nearHaze);
    sky+=vec3<f32>(.068,.029,.134)*cloud*cloud+vec3<f32>(.512,.052,.136)*halo;
    let star=fract(s*95.);
    sky+=vec3<f32>(.68,.74,1.)*step(.957,hash(floor(s*95.)))*exp(-length(star-.5)*14.);
    let lunar=mist(moon*110.)*.79+noise(moon*440.)*.21;
    let surface=vec3<f32>(2.4,.57,.29)*(.43+lunar)+vec3<f32>(.68,.21,.32)*smoothstep(-.07,.04,moon.y);
    sky=mix(sky,surface,edge(r,.066,.0013));
    sky+=vec3<f32>(1.17,.19,.27)*exp(-abs(r-.066)*225.);
    sky=mix(sky,vec3<f32>(.069,.024,.184),smoothstep(.49,.84,cloud)*.77);
    let x=select(-ray.z,ray.x,front);
    let axis=select(abs(ray.x),-ray.z,front);
    let off=select(-eye.z,eye.x,front);
    let slope=vec2<f32>(x,ray.y)/max(.24,axis);
    let travel=select(track,0.,front);
    let shift=vec2<f32>(off-travel,eye.y-1.6);
    sky=towers(sky,s*16.+shift/15.,0.,x);
    sky=towers(sky,slope*8.3+shift/10.4,.53,x);
    if !front {
        sky=towers(sky,slope*3.82+shift/9.2,1.,x);
    }
    return sky;
}

fn dawn(s:vec2<f32>,t:f32)->vec3<f32>{
    let q=s-vec2<f32>(.40,.074);
    let h=max(0.,s.y);
    let halo=exp(-length(q)*5.);
    let violet=vec3<f32>(.13,.096,.24);
    let apricot=vec3<f32>(1.12,.341,.129);
    let land=mist(vec2<f32>(s.x*8.1,2.3));
    let cloud=mist(s*vec2<f32>(4.3,21.)+vec2<f32>(.024*t,7.14));
    var sky=mix(apricot,vec3<f32>(.093,.24,.52),smoothstep(0.,.46,h));
    sky+=vec3<f32>(1.45,.57,.125)*halo;
    sky=mix(sky,vec3<f32>(.465,.197,.293),smoothstep(.42,.65,cloud)*.72);
    sky+=apricot*exp(-abs(cloud-.533)*20.)*.46;
    sky+=vec3<f32>(5.3,3.1,1.51)*edge(length(q),.051,.0017);
    let ridge=(.067*land+.08*noise(vec2<f32>(s.x*2.,6.))-.037)*smoothstep(.063,.39,abs(q.x));
    sky=mix(sky,mix(violet,apricot,.39+halo*.39),1.-smoothstep(ridge,ridge+.001,s.y));
    if s.y<0. {
        let p=vec2<f32>(s.x,-s.y);
        let sea=vec2<f32>(p.x*14.,4./(p.y+.08))+vec2<f32>(.06*t,t*.174);
        let swell=mist(sea+vec2<f32>(0.,t*.25));
        let glint=noise(sea*vec2<f32>(3.6,11.3)-t*.23);
        let width=p.y*.35+.051;
        let streak=exp(-abs(q.x+.11*(swell-.5)+.087*(glint-.5))/width);
        let seaColor=mix(vec3<f32>(.067,.084,.176),vec3<f32>(.453,.203,.231),swell);
        let glitter=streak*(.34+1.4*glint+5.*smoothstep(.68,.85,glint));
        let haze=exp(-p.y*11.);
        sky=mix(seaColor,apricot,haze*.31)+vec3<f32>(1.39,.59,.12)*glitter;
        sky+=vec3<f32>(.31,.18,.15)*smoothstep(.67,.76,swell)*glint;
    }
    return sky;
}

fn outside(eye:vec3<f32>,p:vec3<f32>)->vec3<f32>{
    let t=scene[0].w;
    let phase=scene[1].x;
    let front=scene[1].z>.5;
    let morning=clamp(scene[1].y,0.,1.);
    let glass=vec2<f32>(select(-p.z,p.x,front),p.y);
    let rain=drops(glass*vec2<f32>(5.3,1.71),t,.62)
        +drops(glass*vec2<f32>(13.,4.7)+41.,t,.28)*.64
        +drops(glass*vec2<f32>(24.,9.8)+71.,t,0.)*.46;
    let tangent=select(vec3<f32>(0.,0.,-1.),vec3<f32>(1.,0.,0.),front);
    let wet=select(1.-.87*morning,0.,front);
    let clean=normalize(p-eye);
    let ray=normalize(clean+wet*(tangent*rain.x+vec3<f32>(0.,rain.y,0.)));
    let axis=select(abs(ray.x),-ray.z,front);
    let yaw=atan2(dot(ray,tangent),max(.0001,axis));
    let s=vec2<f32>(yaw,asin(clamp(ray.y,-.9999,.9999)));
    let time=t-8.8;
    let track=select(t*14.7,14.7*(8.89-sqrt(time*time+1.59)),phase>1.5);
    let speed=select(1.,abs(time)/sqrt(time*time+1.59),phase>1.5);
    var col=night(s,ray,eye,track,front);
    if morning>0. {
        col=mix(col,dawn(s,t),morning);
    }
    if front && morning<.01 {
        let q=ray.xy/max(.13,axis);
        // The door opens onto repeated gantries. Their order reverses with the train.
        if phase>1.5 {
            let phaseAt=track/15.;
            let pulse=fract(phaseAt);
            for(var i=6;i>=0;i-=1){
                let slot=f32(i)-floor(phaseAt);
                let ahead=9.+15.*(f32(i)+pulse)+eye.z;
                let plane=q*ahead+vec2<f32>(eye.x,eye.y-1.75);
                let a=abs(plane.x);
                let post=edge(a-2.91,.096,.072)*edge(plane.y-.03,2.21,.059);
                let arch=edge(plane.y-2.44+.37*a,.069,.06)*step(a,3.01);
                let r=length(plane);
                let portal=edge(r-2.45,.074,.026)*step(-1.74,plane.y);
                let incandescent=exp(-abs(r-2.45)*4.)*step(-1.74,plane.y);
                let iris=mix(vec3<f32>(.013,.51,.96),vec3<f32>(1.51,.027,.123),smoothstep(.29,.94,sin(t*1.72+slot*1.44)));
                let fog=smoothstep(.0,.39,f32(i)+pulse)*(1.-smoothstep(65.,98.,ahead));
                col=mix(col,vec3<f32>(.018,.012,.044),max(post,arch)*fog);
                col+=iris*(portal+.42*incandescent)*fog;
            }
        }
        if q.y<0. {
            let rail=(eye.y+.33)/max(.008,-q.y);
            let x=eye.x+rail*q.x;
            let tie=edge(fract((rail-track)*.73)-.5,.11,.07)*(1.-smoothstep(16.,41.,rail));
            let metal=edge(abs(x)-1.04,.074,.04);
            let strip=exp(-abs(abs(x)-1.92)*13.);
            let bed=vec3<f32>(.017,.023,.054)+vec3<f32>(.072,.055,.115)*tie;
            let railColor=bed+vec3<f32>(.48,.43,.74)*metal+vec3<f32>(.12,.72,1.4)*strip;
            col=mix(col,railColor,edge(x,2.5,.136)*smoothstep(0.,.036,-q.y));
        }
    }else if !front {
        // The near viaduct runs on a separate plane from the skyline.
        let samplePos=-p.z-ray.z/max(axis,.125)*4.1-track;
        let height=p.y+ray.y/max(axis,.125)*4.1;
        let cadence=fract(samplePos/24.1+.17)-.5;
        let x=cadence*24.1;
        let mast=edge(x+.113*(height-1.6),.13,.057+.13*speed);
        let crossbar=edge(height-2.62,.073,.063)*edge(x,.97,.43);
        let post=max(mast,crossbar);
        let blur=vec2<f32>(x/(1.14+.77*speed),(height-2.52)*2.9);
        let bulb=exp(-dot(blur,blur));
        let bloom=exp(-length(blur)*.79);
        let fixture=edge(x,.75,.41+.27*speed)*edge(height-2.55,.052,.084);
        col=mix(col,vec3<f32>(.009,.012,.036),post*(.73-.35*speed));
        col+=vec3<f32>(1.68,.53,.097)*(bulb+.31*bloom+1.18*fixture)*(1.-.93*morning);
        let seam=edge(height-.48,.097,.061)+edge(height-.39,.023,.019);
        col=mix(col,vec3<f32>(.07,.052,.098),clamp(.62*seam,0.,1.));
        col+=vec3<f32>(.021,.41,.69)*exp(-abs(height-.53)*34.)*(1.-morning);
        // Ceiling lamps and opposite cabin windows appear as soft, displaced reflections.
        let reflectZ=-p.z-clean.z*2.63/max(.123,abs(clean.x))+.038*rain.x;
        let reflectY=p.y+clean.y*2.63/max(.123,abs(clean.x))+.078*rain.y;
        let reflection=edge(fract(reflectZ*.301+.2)-.5,.28,.067);
        col+=vec3<f32>(.42,.24,.15)*reflection*exp(-abs(reflectY-2.83)*8.);
        col+=vec3<f32>(.051,.072,.151)*edge(reflectY-1.82,.6,.18)*reflection;
    }
    let haze=noise(glass*vec2<f32>(26.,1.6)+.37*noise(glass*7.6));
    let tint=vec3<f32>(.29,.61,1.)+col*.44;
    col=col*(1.-wet*rain.w)+wet*tint*rain.z*.82;
    let runnel=pow(noise(glass*vec2<f32>(78.,1.7)-vec2<f32>(.053*t,-.14*t)+.025*noise(glass*9.)),7.);
    col+=wet*vec3<f32>(.02,.029,.064)*(haze*haze+runnel*1.13);
    return max(vec3<f32>(0.),col);
}

@fragment
fn fragment(v:VertexOutput)->@location(0) vec4<f32>{
    let origin=scene[0].xyz;
    return vec4<f32>(outside(view.world_position-origin,v.world_position.xyz-origin),1.);
}
