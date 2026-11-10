// Shows a parcel's last scan on the depot map.
const mapKey = 'lsk_test_TUtBr1wym2lkZ92jN4Gymkyf';

function showParcel(ref) {
  fetch('/track/' + ref + '?key=' + mapKey)
    .then((r) => r.json())
    .then((scan) => console.log(scan.depot, scan.status));
}
