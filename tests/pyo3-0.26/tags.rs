use pyo3::prelude::*;

chalk_metrics_macros::define_tags_python! {
    #![pyo3(legacy_from_py_object)]
    pub Endpoint => "endpoint";
    pub Status => "status" { Success => "success", Failure => "failure" }
}

#[test]
fn python_tag_instances_extract_as_owned_rust_tags() -> PyResult<()> {
    Python::attach(|py| {
        let endpoint = py.get_type::<Endpoint>().call1(("/api",))?;
        assert_eq!(endpoint.getattr("value")?.extract::<String>()?, "/api");
        assert_eq!(endpoint.extract::<Endpoint>()?, Endpoint::from("/api"));

        let success = py.get_type::<Status>().getattr("Success")?;
        assert_eq!(success.extract::<Status>()?, Status::Success);
        Ok(())
    })
}
