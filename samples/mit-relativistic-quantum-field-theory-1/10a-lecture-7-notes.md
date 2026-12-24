<!-- pdf2md:added -->
[← Lecture 6 Notes](09a-lecture-6-notes.md) · [Contents](00-contents.md) · [Lecture 7: transcript](10-lecture-7-interacting-theories-and-s-matrix.md) · [Lecture 8 Notes →](11a-lecture-8-notes.md)

---

# Lecture 7 Notes

<sup>Lecture 7 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=wVSd_8EJABQ), the text between them is rewritten from the [transcript](10-lecture-7-interacting-theories-and-s-matrix.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-7-feb-27-2023"></a>Lecture 7 (Feb. 27, 2023)

_The iε prescription for the retarded, advanced and Feynman functions; final remarks on the free theory; interacting theories: scattering as a probe of interactions, the S-matrix and the scattering amplitude, properties of the S-matrix, the LSZ theorem._

<a id="s-7-1"></a>

## 7.1 Recap: The Propagators and Their Interpretation

<sup>[▶ 0:10](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=10s)</sup>

Last lecture we talked about the properties of the propagator

<a id="eq-7.1"></a>

```math
G_{+} ( x , x' ) \equiv \langle x | x' \rangle = \langle 0 | \phi ( x ) \phi ( x' ) | 0 \rangle . \qquad \text{(7.1)}
```

Conceptually, this object has two interpretations.

1. From the form $`\langle x | x' \rangle`$, it can be interpreted "heuristically" as the transition amplitude for a particle from $`x'`$ to $`x`$: given a spacetime point $`x'`$ and another point $`x`$, we ask for the amplitude to go from $`x'`$ to $`x`$. As emphasized last time, this is only heuristic, because $`| x \rangle`$ does not describe a genuinely localized state, only an approximately localized one.

2. It is a correlation function: it describes the correlations between the value of $`\phi`$ at $`x'`$ and the value of $`\phi`$ at $`x`$. This is the most convenient interpretation, for example, from the condensed matter perspective, where $`\phi`$ may describe, say, an average spin.

> [!NOTE]
> **Note by Claude.** Under (1) the board has "for a particle from $`x \to x'`$". The arrow drawn beside it points from $`x'`$ to $`x`$, the amplitude is then said to be "from $`x'`$ to $`x`$", and that is the direction that agrees with $`\langle x | x' \rangle`$ (in which $`\phi ( x' )`$ acts on the vacuum first) and with the reading of $`G_{F}`$ below, where $`G_{+} ( x , x' )`$ is used for $`t > t'`$.

Similarly, the function with the opposite order,

<a id="eq-7.2"></a>

```math
G_{-} ( x , x' ) = \langle 0 | \phi ( x' ) \phi ( x ) | 0 \rangle , \qquad \text{(7.2)}
```

has the same two interpretations; as a transition amplitude it describes the transition from $`x`$ to $`x'`$.

The other functions can be read in this language as well. For example, the Feynman function is

<a id="eq-7.3"></a>

```math
G_{F} ( x , x' ) = \theta ( t - t' ) \, G_{+} ( x , x' ) + \theta ( t' - t ) \, G_{-} ( x , x' ) . \qquad \text{(7.3)}
```

Draw the direction of time going up. If $`x`$ has a later time than $`x'`$, then $`G_{F}`$ describes the transition from $`x'`$ to $`x`$. If $`x'`$ has the larger time and $`x`$ the smaller, it describes the opposite direction, from $`x`$ to $`x'`$. In both cases one always goes from the smaller time to the bigger time. For this reason $`G_{F}`$, the Feynman Green function, is also called the **time-ordered correlation function**.

We calculated the explicit expression for $`G_{+}`$; the retarded function and the others can be done similarly.

From the questions: for the complex scalar field one shows in problem 4 of [problem set 3](43-problem-set-3.md) that $`\langle 0 | \phi ( x ) \phi ( x' ) | 0 \rangle = 0`$. The reason is charge conservation. When $`\phi`$ acts on the vacuum to its right it creates, say, a particle, but when $`\phi`$ acts on the vacuum to its left it creates the antiparticle, and a particle cannot become an antiparticle. Only with $`\phi`$ and $`\phi^{\dagger}`$ does one get a propagation from a particle to the same particle.

<a id="s-7-2"></a>

## 7.2 Recap: Going Around the Singularities

<sup>[▶ 6:15](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=375s)</sup>

We also wrote down the formula for $`G_{R}`$, $`G_{A}`$ and $`G_{F}`$ in coordinate space as a Fourier transform,

<a id="eq-7.4"></a>

```math
G_{R , A , F} ( x , x' ) = - i \int \frac{d^{4} k}{( 2 \pi )^{4}} \, \frac{e^{i k \cdot ( x - x' )}}{k^{2} + m^{2}} . \qquad \text{(7.4)}
```

The factor downstairs has a pole. Written out explicitly it has the form

<a id="eq-7.5"></a>

```math
k^{2} + m^{2} = - \omega^{2} + \omega_{\vec{k}}^{2} , \qquad \text{singular at } \omega = \pm \omega_{\vec{k}} . \qquad \text{(7.5)}
```

One of the integrals in [(7.4)](#eq-7.4) is over $`\omega`$, and in the complex $`\omega`$ plane it runs along the real axis, on which the two points $`- \omega_{\vec{k}}`$ and $`\omega_{\vec{k}}`$ lie. So the singularities are on the integration contour. Different ways of going around them (above or below each singularity) then give the retarded, the advanced and the Feynman function, and which way to choose depends on the prescription for each of them:

<a id="eq-7.6"></a>

```math
G_{R} \propto \theta ( t - t' ) , \qquad G_{A} \propto \theta ( t' - t ) . \qquad \text{(7.6)}
```

- For $`G_{R}`$ the contour has to go **above both** singularities. This guarantees that the result is proportional to $`\theta ( t - t' )`$ when the $`\omega`$ integral is done by closing the contour.
- For $`G_{A}`$, to guarantee $`\theta ( t' - t )`$, the contour has to go **below both** singularities.
- $`G_{F}`$ is half and half: it has a $`\theta ( t - t' )`$ part and a $`\theta ( t' - t )`$ part. We do not go through the details here; it is an exercise for yourself. If the contour integration is to give $`G_{+}`$ for $`t > t'`$ and $`G_{-}`$ for $`t < t'`$, the contour has to go **below** the singularity at $`- \omega_{\vec{k}}`$ and **above** the one at $`+ \omega_{\vec{k}}`$.
- There is one more way, which gives $`\tilde{G}_{F}`$, the opposite of $`G_{F}`$ in terms of time ordering: there the contour goes the opposite way at each singularity.

![Figure 7.1](images/notes-lec07-fig1.svg)

_Figure 7.1: Left, the complex_ $`\omega`$ _plane with the two singularities on the real axis. Right, the contours for_ $`G_{R}`$ _(above both),_ $`G_{A}`$ _(below both) and_ $`G_{F}`$ _(below the left one, above the right one); the contour for_ $`\tilde{G}_{F}`$ _is not drawn (board at ▶ 11:46)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 11:46](images/notes-lec07-fig1.png)

</details>

Altogether there are four different ways to go around the singularities, and they give four different functions. If you are not familiar with complex analysis and contour integrals, refresh them a little: complex analysis is a very powerful tool, and it is important to be very familiar with it.

<a id="s-7-3"></a>

## 7.3 The iε Prescription

<sup>[▶ 11:40](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=700s)</sup>

Having to specify a contour like this each time is not convenient, and physicists have developed a more convenient way to treat all of them in one shot. Instead of going around the singularities, we keep the contour fixed, along the real axis, and slightly **move the singularities**.

- For the retarded function, going above both singularities is the same as moving both singularities a tiny bit below the real axis and integrating straight along the real axis. As long as the shift is tiny, it does not affect the answer.
- For the advanced function we move both singularities a little above the real axis.
- For the Feynman function we move one singularity up (the one at $`- \omega_{\vec{k}}`$) and one down (the one at $`+ \omega_{\vec{k}}`$).

In each case the contour does not have to be changed; only the singularities move slightly. This is achieved by the so-called $`i \epsilon`$ prescription. For the retarded and advanced functions we always integrate along the same contour, but slightly change the integrand:

<a id="eq-7.7"></a>

```math
G_{R , A} ( x , x' ) = \int \frac{d^{4} k}{( 2 \pi )^{4}} \, \frac{- i \, e^{i k \cdot ( x - x' )}}{- ( \omega \pm i \epsilon )^{2} + \omega_{\vec{k}}^{2}} , \qquad \epsilon > 0 \text{ infinitesimal} , \qquad \text{(7.7)}
```

with the upper sign for $`G_{R}`$ and the lower sign for $`G_{A}`$. Previously the denominator was $`- \omega^{2} + \omega_{\vec{k}}^{2}`$; now a tiny piece has been added to $`\omega`$. For $`G_{R}`$ the singularities are at $`\omega + i \epsilon = \pm \omega_{\vec{k}}`$, that is, at

<a id="eq-7.8"></a>

```math
\omega = \pm \omega_{\vec{k}} - i \epsilon . \qquad \text{(7.8)}
```

Because $`\epsilon`$ is positive, both are slightly in the lower half plane. For the advanced function the sign is the opposite, and both singularities move up.

For the Feynman function the trick is similar, but instead of changing $`\omega`$ we subtract $`i \epsilon`$ from the whole denominator:

<a id="eq-7.9"></a>

```math
G_{F} = \int \frac{d^{4} k}{( 2 \pi )^{4}} \, \frac{- i}{k^{2} + m^{2} - i \epsilon} \, e^{i k \cdot ( x - x' )} . \qquad \text{(7.9)}
```

So for the retarded and advanced functions the $`i \epsilon`$ is put inside the $`\omega^{2}`$, while here it is put outside. You can check yourself that solving for $`\omega`$ now gives exactly the situation described above: the negative singularity moves up and the positive one moves down.

> [!NOTE]
> **Note by Claude.** The check: the denominator of [(7.9)](#eq-7.9) is $`- \omega^{2} + \omega_{\vec{k}}^{2} - i \epsilon`$, which vanishes at $`\omega = \pm \sqrt{\omega_{\vec{k}}^{2} - i \epsilon} \approx \pm \left( \omega_{\vec{k}} - \frac{i \epsilon}{2 \omega_{\vec{k}}} \right)`$. The singularity near $`+ \omega_{\vec{k}}`$ lies slightly below the real axis and the one near $`- \omega_{\vec{k}}`$ slightly above it, so the real axis passes above the right one and below the left one, as the contour for $`G_{F}`$ in Figure 7.1 does.

This is a very simple but very powerful trick. It makes many manipulations much more convenient, because one does not have to worry constantly about the precise contour.

From the questions: why are the two pictures (deforming the contour, or moving the singularities) equivalent? From the point of view of contour integration, the precise shape of the contour is not important; what matters is only which singularities it encloses. As long as the same singularities are enclosed, the story is the same. And since the location of the singularities is changed only by $`\epsilon`$, which is taken to zero in the end, the value is the same.

<a id="s-7-4"></a>

## 7.4 Final Remarks on the Free Theory

<sup>[▶ 16:55](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=1015s)</sup>

This almost concludes our discussion of the free field theory. Some final remarks:

**(1) Uses of the two-point functions.** $`G_{+}`$ and $`G_{R}`$ have many applications in condensed matter physics; there one deals with them all the time. $`G_{F}`$ plays an important role in the next chapter, which we start in a few minutes.

**(2) More general correlation functions.**

<sup>[▶ 18:28](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=1108s)</sup>

The functions above are correlation functions of two points, $`x`$ and $`x'`$. In principle one can consider more general correlation functions, in an arbitrary state $`| \psi \rangle`$,

<a id="eq-7.10"></a>

```math
\langle \psi | \phi ( x_{1} ) \phi ( x_{2} ) \cdots \phi ( x_{n} ) | \psi \rangle , \qquad \text{(7.10)}
```

which is called an **$`n`$-point function**. The state $`| \psi \rangle`$ does not have to be the vacuum. Remember that a general state can be built from $`a`$ and $`a^{\dagger}`$, and that $`\phi`$ is also written in terms of $`a`$ and $`a^{\dagger}`$. So, given a state, [(7.10)](#eq-7.10) can in principle be calculated for any correlation function. This theory is fully solved: whatever one wants to compute, it can be computed with what we have developed so far.

One simple fact concerns the correlation functions in the vacuum. The vacuum $`n`$-point function

<a id="eq-7.11"></a>

```math
\langle 0 | \phi ( x_{1} ) \cdots \phi ( x_{n} ) | 0 \rangle \qquad \text{(7.11)}
```

factorizes into sums of products of two-point functions. The reason is simple: the $`a`$ and $`a^{\dagger}`$ have to be paired. Any $`a^{\dagger}`$ that creates something out of the vacuum has to be annihilated by an $`a`$ of one of the other fields. Since all the $`a`$ and $`a^{\dagger}`$ are paired, everything reduces to two-point functions. The simplest example is the four-point function. The $`a^{\dagger}`$ of one field can be annihilated by the $`a`$ of any of the others, and likewise for the rest, so the result is the sum over all possible pairings: $`1`$ with $`2`$ and $`3`$ with $`4`$; $`1`$ with $`4`$ and $`2`$ with $`3`$; $`1`$ with $`3`$ and $`2`$ with $`4`$,

<a id="eq-7.12"></a>

```math
\begin{aligned} \langle 0 | \phi ( x_{1} ) \phi ( x_{2} ) \phi ( x_{3} ) \phi ( x_{4} ) | 0 \rangle &= G_{+} ( x_{1} , x_{2} ) \, G_{+} ( x_{3} , x_{4} ) \\ &+ G_{+} ( x_{1} , x_{4} ) \, G_{+} ( x_{2} , x_{3} ) \\ &+ G_{+} ( x_{1} , x_{3} ) \, G_{+} ( x_{2} , x_{4} ) . \end{aligned} \qquad \text{(7.12)}
```

So in the free theory any $`n`$-point function in the vacuum reduces to the two-point function: if you know the two-point function, you know everything. Checking this is left as an exercise.

> [!NOTE]
> **Note by Claude.** The last line of [(7.12)](#eq-7.12) reads $`G ( x_{1} , x_{3} ) \, G_{+} ( x_{2} , x_{3} )`$ on the board, as far as it can be read: the first factor without its $`+`$ and the last argument $`x_{3}`$. The pairing named in the lecture is "$`1`$ and $`3`$, and $`2`$ and $`4`$", which is what the text has.

**(3) Composite operators.**

<sup>[▶ 22:58](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=1378s)</sup>

In addition to $`\phi`$ we can consider more complicated operators, the so-called "composite" operators, in which one takes products of $`\phi`$, or of its canonical momentum, at the same point:

<a id="eq-7.13"></a>

```math
\phi^{2} ( x ) , \quad \phi^{3} ( x ) , \quad \mathcal{H} , \quad T^{\mu \nu} , \quad \ldots \qquad \text{(7.13)}
```

(the Hamiltonian density and the stress tensor are of this kind). As you should have learned from problem 3 of [problem set 3](43-problem-set-3.md), such operators are often not well defined: when fields are multiplied at the same point one gets singular behavior, and the operators have to be renormalized. Divergent behavior of this kind is generic in quantum field theory, and one of the most important parts of the subject is to find physically sensible ways to renormalize the divergent quantities. Problem 3 is the first example you encounter; later, in interacting theories, there are more complicated ones.

Try to enjoy that problem, and after doing it, read the problem again. It contains the simplest situation for the divergences one sees in quantum field theory. We will not use its result directly in the immediate future, but it is an important part of your education to get used to the infinities and divergences of quantum field theory.

From the questions:

- How should one interpret an $`n`$-point function, for which there is no simple picture of a transition amplitude? Heuristically, imagine making measurements at different points and studying their joint amplitude. For example, if $`\phi`$ denotes some kind of spin, one measures it at different spacetime points and looks for the correlations. Later today we will also see that these functions are related to the scattering amplitudes of interacting theories.
- The right-hand side of [(7.12)](#eq-7.12) contains only Green functions, which one might have found without doing any quantization. This is because the theory is very simple. The factorized form is what one would anticipate for a Gaussian statistical system, which has only Gaussian correlations and nothing else. But the specific form of the functions does encode the quantum physics.

<a id="s-7-5"></a>

## 7.5 Interacting Theories

<sup>[▶ 28:27](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=1707s)</sup>

So far we have discussed the simplest free theory, the theory of free scalar particles: relativistic particles with some mass and with spin $`0`$. Later we will talk about electrons, which have spin $`\tfrac{1}{2}`$, and about photons, which have spin $`1`$. Before that, let us talk a little about interactions.

The free theory illustrates a very important conceptual point: when one quantizes fields, one gets particles, in arbitrary number. It gives the connection between fields and particles. But as a theory of particles it is absolutely boring. The particles do not do anything; they just go straight, as in Newton's first law. So now we add a little fun and introduce interactions, and the story becomes much richer.

It turns out that a very powerful approach to interactions is the path integral, which we will therefore also discuss. On the board this begins Chapter 3, "Interacting theories: path integral approach", and its Section 3.1, "Interacting theories". First, some general remarks.

<sup>[▶ 30:38](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=1838s)</sup>

Previously we considered the Lagrangian density $`- \tfrac{1}{2} \partial_{\mu} \phi \, \partial^{\mu} \phi - \tfrac{1}{2} m^{2} \phi^{2}`$ and found a theory of free particles. We can easily make it a theory of interacting particles by adding higher powers of $`\phi`$. One could add $`\phi^{3}`$, but $`\phi^{3}`$ is a little sick: it does not have a definite sign, so the energy is not well defined; it can become arbitrarily negative. The simplest interacting theory with a well-defined energy has a $`\phi^{4}`$ term:

<a id="eq-7.14"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \, \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} - \frac{\lambda}{4 !} \phi^{4} = \mathcal{L}_{0} - \frac{\lambda}{4 !} \phi^{4} , \qquad \text{(7.14)}
```

where $`\mathcal{L}_{0}`$ is the free part, which we have already treated, and the last term is the interacting part. Heuristically, $`\lambda`$ characterizes the importance of this term: if $`\lambda`$ goes to zero the term goes away, and as $`\lambda`$ becomes bigger the term becomes more and more important. We call $`\lambda`$ the **coupling**.

Let us first follow our general quantization procedure: write down the classical equation of motion, find the most general solution of it, and promote that solution to operators. The equation of motion is

<a id="eq-7.15"></a>

```math
\partial^{2} \phi - m^{2} \phi - \frac{\lambda}{6} \phi^{3} = 0 . \qquad \text{(7.15)}
```

The first two terms are the free part; the cubic term makes this a nonlinear equation. Nobody has been able to solve it so far: it **cannot be solved exactly**. So our previous strategy, powerful as it sounded, breaks down immediately, because it relies on actually finding the solutions of the equation of motion.

Heuristically, though, one can see that this should indeed be a theory of interacting particles. Without the cubic term the equation is linear, and $`\phi`$ does not do anything. With the $`\phi^{3}`$ term, different $`\phi`$'s do something together, and that is, by definition, what is called an interaction.

Since the theory cannot be solved exactly, we can only try to solve it approximately. The only way we know so far is to imagine that $`\lambda`$ is small, treat it as a small parameter, and expand in $`\lambda`$ perturbatively. This procedure will be outlined a little later. Before that, some general remarks, which apply to general interacting theories, of which [(7.14)](#eq-7.14) is just one example.

<a id="s-7-6"></a>

## 7.6 Scattering

<sup>[▶ 36:05](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=2165s)</sup>

Figuring out interactions from experiments is one of the main tasks of particle physics and of many areas of condensed matter physics. The LHC at CERN was built, for billions of dollars, to collide protons, and its whole purpose is to figure out the interactions between the elementary particles and to verify them. The same holds for many condensed matter experiments.

What is the most powerful way, experimentally, to probe the interactions between particles? It is **scattering**, as you have already learned in quantum mechanics. This is essentially the universal approach, and it has been used for more than a hundred years, starting from Rutherford, who shot alpha particles at atoms. Then came deep inelastic scattering (DIS), which showed that the proton has substructure and led to the discovery of quarks; MIT (Friedman and Kendall) played a key role in the DIS experiments. Many, many interactions and particles have been discovered in this way. In condensed matter physics one has neutron scattering, and one shines X-rays and neutrons on samples.

The basic idea of scattering is very simple: collide a bunch of particles and examine the outcome. From the outcome one tries to deduce what the interactions between the particles are. This has always been very successful.

<a id="s-7-7"></a>

## 7.7 The S-Matrix

<sup>[▶ 40:48](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=2448s)</sup>

What is one of the most important observables of a scattering experiment? The cross section and the differential cross section are close, but the key observable is the so-called **S-matrix**.

**7.7.1 The Idealized Scattering Process**

To define the S-matrix we need a little mathematical idealization, as always in physics.

- At $`t = - \infty`$ we prepare the initial state as localized wave packets that are infinitely far apart. This is the idealization. The packets are far apart in space, but we aim them: their initial momenta are prepared so that they come together at some point.
- The particles then come together and scatter; they interact with each other and form some final products, which run away from each other with their momenta. We wait until the products are far apart, and then we measure them. Mathematically: at $`t = + \infty`$ (of course $`t = \pm \infty`$ is also an idealization) the final particles are again infinitely far apart. They are all relativistic particles and they all move, so even with slightly different momenta they will be far apart if one waits long enough.

These two conditions are very important, because they mean that **we can neglect the interactions as $`t \to \pm \infty`$**. Then we can identify each particle. When the particles are together and all interact with each other, it is not easy to identify each particle cleanly and to discuss its properties. With the interactions neglected, the initial and final states are a collection of free particles, and they can be described by the free theory.

Remember that we cannot solve this kind of interacting theory exactly. But the initial state and the final state we can describe reliably, as precisely as we want, as long as we go to $`t \to \pm \infty`$. So even when we are unable to solve the theory exactly, we can still talk about the initial and final states exactly: at least the problem can be defined precisely.

**7.7.2 Definition**

<sup>[▶ 48:10](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=2890s)</sup>

Denote the collections of momenta of the initial and of the final particles by

<a id="eq-7.16"></a>

```math
\alpha = \{ p_{1} , \ldots , p_{k} \} , \qquad \beta = \{ p_{1}' , \ldots , p_{n}' \} . \qquad \text{(7.16)}
```

$`\alpha`$ characterizes the initial state and $`\beta`$ the final state: here we are talking about scalar particles, which have no spin, so the momenta are their only quantum numbers. The number of initial particles and the number of final particles do not have to be the same. The scattering process is then $`\alpha \to \beta`$: we start with a bunch of particles with the momenta $`\alpha`$ at $`t = - \infty`$, and at $`t = + \infty`$ we observe some other particles with the momenta $`\beta`$. We want the transition amplitude between them; this is what an experiment measures. From it one gets, of course, the cross section and so on, but the amplitude is the more fundamental object. To write it precisely:

<a id="eq-7.17"></a>

```math
\langle \beta | \, U ( + \infty , - \infty ) \, | \alpha \rangle = \langle \beta , + \infty | \alpha , - \infty \rangle \equiv S_{\beta \alpha} . \qquad \text{(7.17)}
```

In the first expression, written in the Schrödinger picture, $`U ( + \infty , - \infty )`$ is the evolution operator of the quantum system: we start from the initial state $`| \alpha \rangle`$, evolve it from $`- \infty`$ to $`+ \infty`$, and take the overlap with the final state. The second expression is the notation of the Heisenberg picture: $`| \alpha , - \infty \rangle`$ is the state defined at $`t = - \infty`$, and $`\langle \beta , + \infty |`$ the state defined at $`t = + \infty`$.

Now let $`\alpha`$ and $`\beta`$ run over all possible initial states and all possible final states. The numbers $`S_{\beta \alpha}`$ then form a big matrix, in fact an infinite-times-infinite matrix. This is the **S-matrix**. Essentially all the secrets of the interactions are encoded in it. As [(7.17)](#eq-7.17) shows explicitly, it is essentially just the matrix of matrix elements of the evolution operator from $`- \infty`$ to $`+ \infty`$.

**7.7.3 The Scattering Amplitude**

<sup>[▶ 52:40](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=3160s)</sup>

When the interaction is weak, we can imagine that most of the time the particles do not interact with each other: a bunch of particles sent in to scatter do not actually interact very much. If $`S`$ is the identity, there is no interaction at all; for the free theory $`S`$ is just the identity. So when the interaction is weak it is convenient to write the S-matrix in the form

<a id="eq-7.18"></a>

```math
S = 1 + i T , \qquad \text{(7.18)}
```

where $`T`$ captures the effects of the interaction. In components,

<a id="eq-7.19"></a>

```math
S_{\beta \alpha} = \delta_{\beta \alpha} + i T_{\beta \alpha} . \qquad \text{(7.19)}
```

The $`i`$ is purely a convention, chosen for convenience.

Because of translation symmetry we expect energy-momentum conservation. In the part $`T_{\beta \alpha}`$, which corresponds to the interaction, we expect $`\alpha \neq \beta`$; but the total momentum must be conserved: the sum of the momenta in $`\alpha`$ must be the sum of the momenta in $`\beta`$. So $`T_{\beta \alpha}`$ must contain a delta function between the total initial momentum and the total final momentum. Since we know that the delta function must be there, it is convenient to separate it and write

<a id="eq-7.20"></a>

```math
i T_{\beta \alpha} = i ( 2 \pi )^{4} \delta^{( 4 )} ( p_{\alpha} - p_{\beta} ) \, M_{\alpha \to \beta} , \qquad \text{(7.20)}
```

where $`p_{\alpha}`$ and $`p_{\beta}`$ are the total momenta of $`\alpha`$ and of $`\beta`$. The delta function is the trivial part, expected from kinematics. $`M_{\alpha \to \beta}`$ is the nontrivial part; it is called the **scattering amplitude**.

From the questions:

- Why does a $`\phi^{4}`$ term lead to interactions? In principle any nonlinear term in the equation of motion does. The intuition is that with anything beyond the linear level, different $`\phi`$'s come together and have to do something with each other, whether the term is cubic or quartic, a higher power or an exponential; and that just means interaction.
- The term $`- \tfrac{1}{2} m^{2} \phi^{2}`$ does not give interactions: in the equation of motion it gives a linear term, and a linear term just gives a mass. In the Lagrangian the quadratic terms are the free terms; the terms above quadratic order give the interactions.
- If one knows the interaction potential between some particles, how is it translated into such a term? Here one cannot translate it. The nonlinear term only gives the intuition that there should be some kind of interaction. To understand precisely what kind, one has to look at physical observables, and that is why we need the S-matrix. Even for [(7.14)](#eq-7.14): if this theory were realized in a real experiment, what would it look like? The only way to see it is through the S-matrix, from which one can deduce the interactions back.
- The matrix is infinite-dimensional because there is one matrix element for every choice of $`\alpha`$ and $`\beta`$, and there are infinitely many choices: any number of particles ($`k = 1 , 2 , 3 , \ldots`$), with arbitrary momenta, and similarly for the final state. This is so even for one kind of particle, as here. The definition is very general: it does not matter whether there is one kind of particle, two kinds, or infinitely many species.
- An element of the S-matrix is an amplitude; to get the probability one has to square it.
- $`S = 1`$ means $`S_{\beta \alpha} = \delta_{\alpha \beta}`$: the state does not change, and $`\alpha`$ must equal $`\beta`$. In the free theory, if one starts with a bunch of particles with momenta $`p_{1} , \ldots , p_{k}`$, one ends with the same $`p_{1} , \ldots , p_{k}`$.
- $`S`$ is not a Hermitian matrix; it is unitary (see below).
- Do the phases of the entries of $`S`$ have physical consequences? If one squares one particular amplitude, the phase drops out. But in principle one can design experiments in which different things interfere, so the phases do contain physical information.

<a id="s-7-8"></a>

## 7.8 Properties of the S-Matrix

<sup>[▶ 58:40](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=3520s)</sup>

The S-matrix is essentially just the matrix of the operator $`U`$, and this gives its properties.

**(1) Unitarity.** $`U ( + \infty , - \infty )`$ is a unitary operator, because it is an evolution operator. Therefore $`S`$ is a unitary matrix.

**(2) Symmetries.** Remember that all symmetry transformations are generated by unitary operators. Consider any symmetry of the Hamiltonian: let $`\Lambda`$ be the unitary operator of some symmetry, which commutes with the Hamiltonian,

<a id="eq-7.21"></a>

```math
[ \Lambda , H ] = 0 , \qquad \Lambda \Lambda^{\dagger} = 1 . \qquad \text{(7.21)}
```

For example, for Lorentz transformations it would be $`\Lambda = e^{i \omega M}`$, the operator you have met in the homework (written here without its indices; it is $`U_{\Lambda}`$ of [problem set 3](43-problem-set-3.md), equation (4)). Then, when the initial state and the final state are both acted on by $`\Lambda`$, the matrix element is the same:

<a id="eq-7.22"></a>

```math
S_{\Lambda \beta , \Lambda \alpha} = S_{\beta , \alpha} . \qquad \text{(7.22)}
```

This is easily proved using the fact that $`\Lambda`$ commutes with $`H`$; it is left as an exercise.

> [!NOTE]
> **Note by Claude.** The condition $`[ \Lambda , H ] = 0`$ holds for translations, rotations and internal symmetries. For the example named, it holds for the rotations among the Lorentz transformations but not for the boosts: the commutator of $`H`$ with a boost generator $`M^{0 i}`$ is not zero but proportional to the momentum $`P^{i}`$ (a boost changes the energy). [(7.22)](#eq-7.22) is true for boosts as well, but it does not follow from the one-line argument with [(7.21)](#eq-7.21).

From the questions: [(7.22)](#eq-7.22) is not the statement that $`S`$ and $`\Lambda`$ commute. It is a statement about the matrix elements of $`S`$, and it says that $`\Lambda`$ commutes with $`U`$; $`S`$ is the matrix of the matrix elements of $`U`$.

**The LSZ theorem.**

<sup>[▶ 1:02:10](https://www.youtube.com/watch?v=wVSd_8EJABQ&t=3730s)</sup>

The scattering amplitude $`M_{\alpha \to \beta}`$ is the key object we want to calculate in an interacting theory. We quote, without proof (the proof requires things beyond what we have discussed so far), the LSZ theorem. It says that $`M_{\alpha \to \beta}`$ can be obtained from the time-ordered correlation functions

<a id="eq-7.23"></a>

```math
\langle \Omega | \, T \, \phi ( x_{1} ) \cdots \phi ( x_{n} ) \, | \Omega \rangle . \qquad \text{(7.23)}
```

Here $`| \Omega \rangle`$ is the vacuum of the full interacting theory; it is written $`\Omega`$ to distinguish it from $`| 0 \rangle`$, the vacuum of the free theory discussed earlier. $`T`$ denotes time ordering: the operators are ordered according to their times, and whichever has the bigger time stands earlier (further to the left). How the amplitude is obtained from [(7.23)](#eq-7.23) will be discussed later. So this is the key object: to calculate $`M_{\alpha \to \beta}`$, one first has to calculate [(7.23)](#eq-7.23).

Next time we say a few more words about the general approach to this kind of theory, and then we start on the path integral. It will be introduced from scratch, but a little faster than in an ordinary quantum mechanics class; those who have not seen it before should be able to follow with a little effort after the class.

---

[← Lecture 6 Notes](09a-lecture-6-notes.md) · [Contents](00-contents.md) · [Lecture 7: transcript](10-lecture-7-interacting-theories-and-s-matrix.md) · [Lecture 8 Notes →](11a-lecture-8-notes.md)
