//! Native Windows GPU renderer. Requires a current OpenGL 3.3 context.
//! No third-party crates are used by this library.
use std::{ffi::c_char, mem::transmute};
#[link(name = "opengl32")]
extern "system" {
    fn wglGetProcAddress(name: *const u8) -> usize;
    fn glDrawArrays(mode: u32, first: i32, count: i32);
    fn glGetIntegerv(name: u32, value: *mut i32);
    fn glGenTextures(n: i32, t: *mut u32);
    fn glDeleteTextures(n: i32, t: *const u32);
    fn glBindTexture(target: u32, id: u32);
    fn glTexParameteri(target: u32, key: u32, val: i32);
    fn glViewport(x: i32, y: i32, w: i32, h: i32);
    fn glIsEnabled(cap: u32) -> u8;
    fn glEnable(cap: u32);
    fn glDisable(cap: u32);
    fn glReadPixels(x: i32, y: i32, w: i32, h: i32, format: u32, ty: u32, data: *mut f32);
    fn glTexImage2D(
        target: u32,
        level: i32,
        internal: i32,
        w: i32,
        h: i32,
        border: i32,
        format: u32,
        ty: u32,
        data: *const u8,
    );
    fn glCopyTexSubImage2D(
        target: u32,
        level: i32,
        dx: i32,
        dy: i32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    );
    fn glCopyTexImage2D(
        target: u32,
        level: i32,
        format: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        border: i32,
    );
}
macro_rules! api{
 ($($f:ident($($arg:ty),*) -> $ret:ty;)*)=>{
 #[allow(non_snake_case)]
 struct Api{$($f:unsafe extern "system" fn($($arg),*)->$ret,)*}
 impl Api{unsafe fn load()->Result<Self,String>{Ok(Self{$($f:{
 let p=wglGetProcAddress(concat!(stringify!($f),"\0").as_ptr());
 if p<=3||p==usize::MAX{return Err(stringify!($f).into())}
 transmute::<usize,unsafe extern "system" fn($($arg),*)->$ret>(p)
 },)*})}}
 }}
api! {
 glCreateProgram()->u32;
 glCreateShader(u32)->u32;
 glShaderSource(u32,i32,*const *const u8,*const i32)->();
 glCompileShader(u32)->();
 glGetShaderiv(u32,u32,*mut i32)->();
 glGetShaderInfoLog(u32,i32,*mut i32,*mut c_char)->();
 glAttachShader(u32,u32)->();
 glDeleteShader(u32)->();
 glLinkProgram(u32)->();
 glGetProgramiv(u32,u32,*mut i32)->();
 glUseProgram(u32)->();
 glDeleteProgram(u32)->();
 glGenVertexArrays(i32,*mut u32)->();
 glBindVertexArray(u32)->();
 glDeleteVertexArrays(i32,*const u32)->();
 glGetUniformLocation(u32,*const u8)->i32;
 glUniform1fv(i32,i32,*const f32)->();
 glUniform1i(i32,i32)->();
 glActiveTexture(u32)->();
 glGenFramebuffers(i32,*mut u32)->();
 glBindFramebuffer(u32,u32)->();
 glDeleteFramebuffers(i32,*const u32)->();
 glFramebufferTexture2D(u32,u32,u32,u32,i32)->();
}
const TEX: u32 = 0x0de1;
pub struct Renderer {
    api: Api,
    program: u32,
    tex: [u32; 5],
    pub levels: [f32; 29],
    epoch: f32,
    step: f32,
    previous: Vec<usize>,
    hold_until: f32,
    size: [i32; 2],
    params: i32,
    pass: i32,
}
impl Renderer {
    /// # Safety
    /// A valid OpenGL context must be current on this thread.
    pub unsafe fn new() -> Result<Self, String> {
        let a = Api::load()?;
        let program = (a.glCreateProgram)();
        for (kind, src) in [
            (
                0x8B31,
                "#version 330 core
 out vec2 uv;
 void main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);uv=p;gl_Position=vec4(p*2.-1.,0.,1.);}",
            ),
            (0x8B30, include_str!("surface.frag")),
        ] {
            let sh = (a.glCreateShader)(kind);
            (a.glShaderSource)(sh, 1, &src.as_ptr(), &(src.len() as i32));
            (a.glCompileShader)(sh);
            let mut ok = 0;
            (a.glGetShaderiv)(sh, 0x8b81, &mut ok);
            if ok == 0 {
                let mut msg = [0u8; 2048];
                let mut len = 0;
                (a.glGetShaderInfoLog)(sh, 2048, &mut len, msg.as_mut_ptr().cast());
                return Err(String::from_utf8_lossy(&msg[..len as usize]).into_owned());
            }
            (a.glAttachShader)(program, sh);
            (a.glDeleteShader)(sh);
        }
        (a.glLinkProgram)(program);
        let mut ok = 0;
        (a.glGetProgramiv)(program, 0x8b82, &mut ok);
        if ok == 0 {
            return Err("GPU program link failed".into());
        }
        let loc = |s: &[u8]| (a.glGetUniformLocation)(program, s.as_ptr());
        (a.glUseProgram)(program);
        (a.glUniform1i)(loc(b"lastFrame\0"), 1);
        (a.glUseProgram)(0);
        (a.glUseProgram)(program);
        (a.glUniform1i)(loc(b"held\0"), 2);
        (a.glUseProgram)(0);
        (a.glUseProgram)(program);
        (a.glUniform1i)(loc(b"neighbors\0"), 3);
        (a.glUseProgram)(0);
        let mut tex = [0; 5];
        glGenTextures(5, tex.as_mut_ptr());
        Ok(Self {
            params: loc(b"u[0]\0"),
            pass: loc(b"stage\0"),
            api: a,
            program,
            tex,
            size: [0; 2],
            previous: vec![],
            levels: [0.; 29],
            epoch: -1.,
            step: 0.,
            hold_until: 0.,
        })
    }
    /// # Safety
    /// Use the original context or one in the same share group.
    pub unsafe fn draw(&mut self, mut values: [f32; 128], path: &[usize], probes: &[Vec<usize>]) {
        let a = &self.api;
        let mut v = [0; 4];
        glGetIntegerv(0x0ba2, v.as_mut_ptr());
        let [x, y, w, h] = v;
        if w < 1 || h < 1 {
            return;
        }
        values[15] = w as f32 / h as f32;
        values[41] = if self.size == [w, h] && self.previous == path {
            1.
        } else {
            0.
        };
        let resized = self.size != [w, h];
        self.size = [w, h];
        self.previous.clear();
        self.previous.extend_from_slice(path);
        values[42] = if values[41] > 0. && values[0] < self.hold_until {
            1.
        } else {
            0.
        };
        values[123] = if self.epoch == values[120] {
            values[41]
        } else {
            0.
        };
        self.epoch = values[120];
        if self.step != values[122] {
            values[121] = 0.;
        }
        self.step = values[122];
        let mut vao = 0;
        (a.glGenVertexArrays)(1, &mut vao);
        (a.glBindVertexArray)(vao);
        (a.glUseProgram)(self.program);
        (a.glUniform1fv)(self.params, 128, values.as_ptr());
        const FB: u32 = 0x8d40;
        const RGBA16F: u32 = 0x881a;
        let mut original = 0;
        glGetIntegerv(0x8ca6, &mut original);
        let mut fb = 0;
        (a.glGenFramebuffers)(1, &mut fb);
        let scissor = glIsEnabled(0x0c11) != 0;
        let blend = glIsEnabled(0x0be2) != 0;
        glDisable(0x0c11);
        glDisable(0x0be2);
        for i in [4, 3, 2, 1, 0] {
            (a.glActiveTexture)(
                0x84c0
                    + if i == 3 {
                        0
                    } else if i == 4 {
                        3
                    } else {
                        i
                    },
            );
            glBindTexture(TEX, self.tex[i as usize]);
            if resized {
                glTexParameteri(TEX, 0x2801, 0x2601);
                glTexParameteri(TEX, 0x2800, 0x2601);
                glTexParameteri(TEX, 0x2802, 0x812f);
                glTexParameteri(TEX, 0x2803, 0x812f);
                glTexImage2D(
                    TEX,
                    0,
                    RGBA16F as i32,
                    w,
                    h,
                    0,
                    0x1908,
                    0x1406,
                    std::ptr::null(),
                );
            }
        }
        // Keep signed levels and headroom between modules. Only VIDEO OUT
        // converts to the presentation framebuffer.
        self.levels.fill(0.);
        for chain in probes
            .iter()
            .map(Vec::as_slice)
            .chain(std::iter::once(path))
        {
            (a.glBindFramebuffer)(FB, fb);
            glViewport(0, 0, w, h);
            let mut input = 0;
            for &pass in chain.iter().filter(|&&n| n != 11) {
                let dst = 3 - input;
                (a.glActiveTexture)(0x84c0);
                glBindTexture(TEX, self.tex[input]);
                (a.glFramebufferTexture2D)(FB, 0x8ce0, TEX, self.tex[dst], 0);
                (a.glUniform1i)(self.pass, pass as i32);
                glDrawArrays(4, 0, 3);
                if pass == 28 {
                    (a.glActiveTexture)(0x84c3);
                    glCopyTexSubImage2D(TEX, 0, 0, 0, 0, 0, w, h);
                }
                if pass == 20 || (pass == 22 && values[42] == 0.) {
                    if pass == 22 {
                        self.hold_until = values[0] + values[69];
                    }
                    (a.glActiveTexture)(if pass == 20 { 0x84c1 } else { 0x84c2 });
                    glCopyTexImage2D(TEX, 0, RGBA16F, 0, 0, w, h, 0);
                }
                input = dst;
            }
            if let Some(&node) = chain.last().filter(|&&n| n != 11) {
                // Only image-to-control branches need a luminance sample.
                let mut rgb = [0f32; 4];
                glReadPixels(w / 2, h / 2, 1, 1, 0x1908, 0x1406, rgb.as_mut_ptr());
                self.levels[node] = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
            } else {
                (a.glBindFramebuffer)(FB, original as u32);
                glViewport(x, y, w, h);
                if scissor {
                    glEnable(0x0c11)
                }
                (a.glActiveTexture)(0x84c0);
                glBindTexture(TEX, self.tex[input]);
                (a.glUniform1i)(self.pass, 11);
                glDrawArrays(4, 0, 3);
            }
        }
        (a.glDeleteFramebuffers)(1, &fb);
        if blend {
            glEnable(0x0be2)
        }
        for unit in [3, 2, 1] {
            (a.glActiveTexture)(0x84c0 + unit);
            glBindTexture(TEX, 0);
        }
        (a.glActiveTexture)(0x84c0);
        glBindTexture(TEX, 0);
        (a.glBindVertexArray)(0);
        (a.glDeleteVertexArrays)(1, &vao);
        (a.glUseProgram)(0);
    }
    /// # Safety
    /// Call once before destroying the active GL context.
    pub unsafe fn destroy(&self) {
        glDeleteTextures(5, self.tex.as_ptr());
        (self.api.glDeleteProgram)(self.program)
    }
}
