document.getElementById('button-collapse').addEventListener('click', function (event) {
	document.body.classList.toggle('collapsed');
});
document.getElementById('button-close').addEventListener('click', function () {
	document.body.classList.add('closed');
	window.history.pushState({}, '', '/');
});
document.getElementById('button-back').addEventListener('click', function () {
	window.history.back();
});
document.getElementById('button-forward').addEventListener('click', function () {
	window.history.forward();
});
document.getElementById('button-reload').addEventListener('click', function () {
	window.location.reload();
});

const pageCache = new Map();
let navigationId = 0;
const loadingImages = [170, 169, 168, 167].map(number => {
	const image = new Image();
	image.alt = 'Loading...';
	image.className = 'loading-image pixelated-2x';
	image.src = 'https://cdn.polgarand.org/windows/shell32-avi/tshell32_' + number + '.gif';
	return image;
});

function getJsonPath(path) {
	return (path === '/' || path === '') ? '/index.json' : path + '.json';
}

function resetUiState() {
	document.body.classList.remove('collapsed');
	document.body.classList.remove('closed');
}

function randomLoadingImage() {
	return loadingImages[Math.floor(Math.random() * loadingImages.length)];
}

function showLoadingState() {
	const content = document.querySelector('.content');
	if (content) {
		content.replaceChildren(randomLoadingImage());
	}
}

function showPostImageLoadingStates() {
	if (!window.location.pathname.startsWith('/posts/')) return;

	document.querySelectorAll<HTMLImageElement>('.content article img:not(.loading-image)').forEach(image => {
		if (image.complete || image.parentElement.classList.contains('post-image-loading')) return;

		const container = document.createElement('span');
		container.className = 'post-image-loading';
		const loader = randomLoadingImage().cloneNode(true) as HTMLImageElement;
		loader.alt = 'Loading photo...';
		image.before(container);
		container.append(image, loader);

		const finishLoading = () => {
			image.removeEventListener('load', finishLoading);
			image.removeEventListener('error', finishLoading);
			container.replaceWith(image);
		};
		image.addEventListener('load', finishLoading);
		image.addEventListener('error', finishLoading);
		if (image.complete) finishLoading();
	});
}

async function loadContent(json, fetchUrl?: string) {
	// Check cache first
	if (pageCache.has(json)) {
		return pageCache.get(json);
	}

	const response = await fetch(fetchUrl || json);
	const data = await response.json();
	pageCache.set(json, data);
	return data;
}

async function navigateToJson(json, fetchUrl?: string) {
	const currentNavigation = ++navigationId;
	resetUiState();
	const isCached = pageCache.has(json);
	let minimumLoadingTime = Promise.resolve();
	if (!isCached) {
		showLoadingState();
		// Give users at least a second to enjoy the cool loading animation.
		minimumLoadingTime = new Promise<void>(resolve => setTimeout(resolve, 1000));
	}
	const data = await loadContent(json, fetchUrl);
	if (currentNavigation !== navigationId) return;

	await Promise.all([handleStyleTags(data), minimumLoadingTime]);
	if (currentNavigation === navigationId) {
		replaceContent(data);
	}
}

function handleStyleTags(data): Promise<void> {
	const pageSpecificStyleTags = document.querySelectorAll('link.page-specific-css');
	pageSpecificStyleTags.forEach(style => style.remove());

	return new Promise((resolve) => {
		if (!data.css) {
			resolve();
		} else {
			const head = document.querySelector('head');
			const style = document.createElement('link');
			style.rel = 'stylesheet';
			style.href = '/assets/' + data.css;
			style.classList.add('page-specific-css');
			head.appendChild(style);

			style.onload = () => {
				resolve();
			};
		}
	});
}

function replaceContent(data) {
	const content = document.querySelector('.content');
	content.innerHTML = data.content;
	showPostImageLoadingStates();
	registerLinkHandlers();
}

function handleLinkClick(event) {
	const link = event.currentTarget;
	const href = link.getAttribute('href');

	// If the link is external, don't do anything.
	if (href.startsWith('http')) {
		return;
	}

	// If the link is a hash, don't do anything.
	if (href.startsWith('#')) {
		return;
	}

	event.preventDefault();

	window.history.pushState({}, '', link.href);

	const json = getJsonPath(href);
	navigateToJson(json);
}

function registerLinkHandlers() {
	const links = document.querySelectorAll('a');
	links.forEach(link => {
		link.removeEventListener('click', handleLinkClick);
		link.addEventListener('click', handleLinkClick);
	});
}

(function () {
	window.addEventListener('popstate', function () {
		if (location.hash !== '') {
			return;
		}

		const pathname = location.pathname;
		const json = getJsonPath(pathname);
		navigateToJson(json, location.origin + json);
	});

	showPostImageLoadingStates();
	registerLinkHandlers();
})();
