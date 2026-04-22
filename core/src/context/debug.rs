//! Debug API for QuickJS.
//!
//! This module provides access to debug functionality like inspecting
//! local variables at different stack levels.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::ffi::CStr;

use crate::{qjs, Ctx, Value};

/// A local variable from a JavaScript stack frame.
///
/// This struct represents a variable (either an argument or a local variable)
/// captured at a specific point during JavaScript execution.
#[derive(Debug)]
pub struct LocalVar<'js> {
    /// The name of the variable.
    pub name: String,
    /// The value of the variable.
    pub value: Value<'js>,
    /// Whether this is an argument (true) or a local variable (false).
    pub is_arg: bool,
    /// The scope level of the variable.
    pub scope_level: i32,
}

impl<'js> Ctx<'js> {
    /// Get the current call stack depth.
    ///
    /// Returns the number of stack frames currently on the JavaScript call stack.
    /// This is useful for debugging and profiling purposes.
    ///
    /// # Example
    /// ```ignore
    /// ctx.with(|ctx| {
    ///     let depth = ctx.stack_depth();
    ///     println!("Current stack depth: {}", depth);
    /// });
    /// ```
    pub fn stack_depth(&self) -> i32 {
        unsafe { qjs::JS_GetStackDepth(self.as_ptr()) }
    }

    /// Get local variables at a specific stack level.
    ///
    /// - `level = 0` is the current frame
    /// - `level = 1` is the caller's frame
    /// - and so on...
    ///
    /// Returns `None` if the level is invalid or no variables are available.
    ///
    /// # Example
    /// ```ignore
    /// ctx.with(|ctx| {
    ///     if let Some(vars) = ctx.local_variables_at_level(0) {
    ///         for var in vars {
    ///             println!("{}: {:?} (is_arg: {})", var.name, var.value, var.is_arg);
    ///         }
    ///     }
    /// });
    /// ```
    pub fn local_variables_at_level(&self, level: i32) -> Option<Vec<LocalVar<'js>>> {
        unsafe {
            let mut count: ::core::ffi::c_int = 0;
            let mut vars_ptr: *mut qjs::JSDebugLocalVar = core::ptr::null_mut();
            let ret = qjs::JS_GetLocalVariablesAtLevel(
                self.as_ptr(),
                level,
                &mut vars_ptr,
                &mut count,
            );

            if ret < 0 || vars_ptr.is_null() || count <= 0 {
                return None;
            }

            let mut result = Vec::with_capacity(count as usize);

            for i in 0..count as usize {
                let var = &*vars_ptr.add(i);

                // Convert name to String
                let name = if var.name.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr(var.name)
                        .to_str()
                        .unwrap_or("")
                        .to_string()
                };

                // Clone the JSValue by duplicating it (JS_GetLocalVariablesAtLevel gives us ownership)
                // We need to dup first because we're converting to our Value type which will take ownership
                let js_value = qjs::JS_DupValue(self.as_ptr(), var.value);
                let value = Value::from_js_value(self.clone(), js_value);

                result.push(LocalVar {
                    name,
                    value,
                    is_arg: var.is_arg,
                    scope_level: var.scope_level,
                });
            }

            // Free the original array (this also frees the names and values)
            qjs::JS_FreeLocalVariables(self.as_ptr(), vars_ptr, count);

            Some(result)
        }
    }
}
