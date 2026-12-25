pub(crate) fn member_of(package_id: &str) -> &str {
    let Some((url, version)) = package_id.split_once('#') else {
        return package_id.split(' ').next().unwrap_or(package_id);
    };
    if let Some((name, _)) = version.split_once('@') {
        return name;
    }
    let path = url.split('?').next().unwrap_or(url);
    path.rsplit('/').next().unwrap_or(path)
}
