# setup.sh: makes three files under site/ writable by everyone, as a careless upload might,
# and makes sure no other file is. o+w adds write for others; o-w takes it away.
chmod o-w 'site/css/main.css' 'site/index.html' 'site/robots.txt' 'site/track.html'
chmod o+w 'site/config/site.ini' 'site/js/track.js' 'site/uploads/manifest-1102.csv'
echo "setup done: three files under site/ world-writable"
