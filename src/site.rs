#![allow(non_snake_case)]
use crate::{observer::Watcher, shared::TAP_ID};
use std::ffi::c_void;
use windows::{
    core::{implement, IUnknown, Interface, Result, GUID, HRESULT},
    Win32::{
        Foundation::{
            BOOL, CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_FAIL, E_NOINTERFACE,
            E_POINTER,
        },
        System::{
            Com::{IClassFactory, IClassFactory_Impl},
            Ole::{IObjectWithSite, IObjectWithSite_Impl},
        },
        UI::Xaml::Diagnostics::{IVisualTreeService, IVisualTreeServiceCallback, IXamlDiagnostics},
    },
};

#[implement(IClassFactory)]
struct Factory;
impl IClassFactory_Impl for Factory {
    fn CreateInstance(
        &self,
        outer: &Option<IUnknown>,
        iid: *const GUID,
        out: *mut *mut c_void,
    ) -> Result<()> {
        if iid.is_null() || out.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe {
            *out = std::ptr::null_mut();
        }
        if outer.is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let site: IObjectWithSite = Site.into();
        unsafe { site.query(&*iid, out).ok() }
    }
    fn LockServer(&self, _: BOOL) -> Result<()> {
        Ok(())
    }
}

#[implement(IObjectWithSite)]
struct Site;
impl IObjectWithSite_Impl for Site {
    fn SetSite(&self, site: &Option<IUnknown>) -> Result<()> {
        let Some(site) = site else { return Ok(()) };
        let diagnostics: IXamlDiagnostics = site.cast()?;
        let service: IVisualTreeService = site.cast()?;
        let callback: IVisualTreeServiceCallback = Watcher { diagnostics }.into();
        // Advise can synchronously enumerate existing UI on the XAML thread.
        // Run it away from that thread to avoid blocking its dispatcher.
        let subscription = Subscription(service, callback);
        std::thread::Builder::new()
            .spawn(move || subscription.start())
            .map_err(|_| windows::core::Error::from(E_FAIL))?;
        Ok(())
    }
    fn GetSite(&self, _: *const GUID, out: *mut *mut c_void) -> Result<()> {
        if !out.is_null() {
            unsafe {
                *out = std::ptr::null_mut();
            }
        }
        Err(E_NOINTERFACE.into())
    }
}

// Only the diagnostics registration crosses threads. Advise dispatches
// visual callbacks to their owning UI threads. No UIElement crosses threads.
struct Subscription(IVisualTreeService, IVisualTreeServiceCallback);
unsafe impl Send for Subscription {}
impl Subscription {
    fn start(self) {
        unsafe {
            use windows::Win32::System::Com::*;
            if CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED).is_ok() {
                let _ = self.0.AdviseVisualTreeChange(&self.1);
                drop(self);
                CoUninitialize();
            }
        }
    }
}

#[no_mangle]
unsafe extern "system" fn DllGetClassObject(
    clsid: *const GUID,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if clsid.is_null() || iid.is_null() || out.is_null() {
        return E_POINTER;
    }
    *out = std::ptr::null_mut();
    if *clsid != GUID::from_u128(TAP_ID) {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = Factory.into();
    factory.query(&*iid, out)
}

#[no_mangle]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    HRESULT(1)
}
