'use strict';
require('./draw/probe.cjs');
require('./draw/material-probe.cjs');
require('./train_lifecycle/stencil-lifecycle.cjs');
require('./export-order.cjs');
console.log('Scene order and Train lifecycle replay passed'+(process.argv.includes('--write')?' (--write explicitly enabled)':' (compare only)'));
