import real from '../src/index';
import * as adapter from '../src/verify/adapter';

const glued = Object.assign({}, real, adapter);
glued.toDate = (...args) => {
  adapter.toDate(...args);
  return real.toDate(...args);
};

export default glued;
