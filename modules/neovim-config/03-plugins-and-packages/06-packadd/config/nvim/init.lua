-- greet is in pack/course/opt, so it waits to be loaded.
-- Load it on the empty line below, before the setup line:

require("greet").setup({ greeting = "Hi" })
