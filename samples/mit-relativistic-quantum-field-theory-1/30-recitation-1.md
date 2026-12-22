[← Lecture 26 Notes](29a-lecture-26-notes.md) · [Contents](00-contents.md) · [Recitation 2 →](31-recitation-2.md)

---

# Recitation 1

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_rec01.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-recitation-1"></a>Recitation 1

**Wentao Cui**

**February 12, 2023**

</div>

# <a id="s-logistics"></a>Logistics

<a id="contact-information"></a>Contact Information:

```math
\begin{array}{lcl}
\bullet & \text{TA:} & \text{Wentao Cui} \\ 
\bullet & \text{Recitation:} & \text{Friday 4-5pm, Room 4-163} \\ 
\bullet & \text{Ofce Hour:} & \text{Monday 6:30-7:30pm, Room 8-320} \\ 
\end{array}
```

<a id="texts"></a>Texts: Peskin and Schroeder: An Introduction to Quantum Field Theory $`( + , - , - , - )`$ Weinberg, Volume 1: The Quantum Theory of Fields, Foundations $`( - , + , + , + )`$ Schwartz: Quantum Field Theory and the Standard Model $`( + , - , - , - )`$ Srednicki: Quantum Field Theory $`( - , + , + , + )`$

```math
c . f . \text{ Hong } : ( - , + , + , + )
```

<a id="01-preliminaries"></a>

## 1 Preliminaries

### <a id="s-1-1-relativistic-quantum-mechanics-why-qft"></a>1.1 Relativistic Quantum Mechanics: Why QFT?

Often, it is written that QFT = QM + SR. Physicists say this with nearing a century of experience bourne from confusion and pain due to the limitations of the theories they built to describe physical phenomena. When learning the subject, one is presented with a polished product that is often unmotivated, a big black box that works. Hence, as one is churning the heavy machinery that is QFT to produce some sensible result, it can be difcult to see why we need it at all. For instance, why do we need felds? But QFT is not abstraction for the sake of abstraction, and if there was a simpler theory that described particle physics we would have found it. In light of this, I’d like to begin today by making extremely explicit why quantum mechanics alone fails to describe the physics of very small scales.

<a id="fact-1"></a>**Fact 1**: Ordinary (non-relativistic) QM breaks down at short distances.

In ordinary QM, let us consider the simplest possible system–a particle in a box. By the uncertainty principle, we know that $`\Delta x \Delta p \gtrsim \hbar`$. Hence, if we confne our particle to scales $`\sim \hbar /c`$, then the momentum becomes relativistic, and we cannot ignore relativistic corrections.

Having realized this as a physicist in the mid-1920s, one’s programme may be to extend quantum mechanics to include relativity. The naı̈ve extension, which we can call ‘relativistic quantum mechanics’, would be to generalize the Schrödinger equation using the relativistic dispersion relation. There is a wavefunction giving the probability at time $`t`$ to fnd particle 1 at $`x_{1}`$, particle 2 at $`x_{2}`$, and so on.

<a id="fact-2"></a>**Fact 2**: Relativistic quantum mechanics is inconsistent.

Let us return to our particle in a very small box, where $`\Delta p`$ is ultrarelativistic, say many times the mass of our particle. Here we use a principle from SR, namely the dispersion relation. This tells us that $`\Delta E`$<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_rec01.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p2" href="pdf/mit8_323_s23_rec01.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></span> is also very large. Now, with high probability the energy of the system is much larger than the rest mass of the particle. In fact, there is now enough energy to spontaneously create more particles, so that the particle number is also probabilistic. This can also be seen using the energy-time uncertainty relation: if one stares at a patch of vacuum for a very short time, the notion of how many particles there are is an ill-defned notion. This is impossible to explain in relativistic quantum mechanics where particle number is constant, or maybe at best you might be able to extend the theory so there is some upper bound. We need something more, and this observation begins the high road to quantum feld theory.

- <a id="01-preliminaries--note"></a>Note: in QFT, the frst mechanism is explained by the ability to rip particles straight out of the vacuum if the local energy is high enough. The energy-time problem is explained by virtual particles, which only ‘exist’ for short periods of time, popping in and out of existence. Far be it from static and boring, in QFT the vacuum is a swirling, boiling sea with profoundly rich dynamics.

### <a id="s-1-2-units"></a>1.2 Units

<a id="dimensionful-quantities-in-qft"></a>**Dimensionful Quantities in QFT**<br>
In all of physics, there are 4 basic dimensionful units from which any dimensionful unit can be derived. These measure time $`[ T ]`$, length $`[ L ]`$, mass $`[ M ]`$, and temperature $`[ T ]`$. In this course we ignore temperature. In Newtonian mechanics, these are all unrelated. Let’s see what happens in QFT. For convenience, let’s also add $`p ( [ MLT^{- 1} ] )`$ and $`E ( [ ML^{2} T^{- 2} ] ) .`$

![Figure 1 (p. 2)](images/mit8_323_s23_rec01-fig-p002-1.png)

_Figure 1 (p. 2)_

We know that QFT = QM + SR. Each of the theories on the right is characterized by a fundamental dimensionful quantity. In special relativity, we have $`c \sim 3 \cdot 1 0^{8} ms^{- 1}`$. It determines the speed of causality relating the structure of space to the structure of time, and determines the dispersion relation relating momentum to mass-energy. In quantum mechanics, $`\hbar \sim 1 . 1 \cdot 1 0^{- 3 4} kg m^{2} s^{- 1}`$ determines the intensity of quantum probability fuctuations, demarcating the scale at which the sum over all histories in the path integral can be approximated by the principle of least action. From the perspective of the uncertainty relation, it relates position to momentum, or energy to time.

It fgures then, that QFT should include both. All these quantities are now related. For instance, generically when we increase the energy $`E`$, we increase the momentum $`p`$ of our particles, and have access to higher mass, heavier particles. By quantum mechanics, this means that characteristic times and distances involved in high energy processes are very short. For this reason, the feld surrounding QFT is often called high energy physics.

<a id="natural-units"></a>**Natural Units**<br>
There’s a trick we can use to get these results for free just by introducing some notation. This is the idea of ‘natural units’, by which we write $`\hbar = c = 1`$. It’s common when starting out to look at this and get confused. How can we set a dimensionful quantity equal to 1? This is not what we’re doing, rather it is a shorthand which hides the dimension. What we’re really doing is setting two types of measurements equal to one another: time and length. Measuring distance in time units is something all of us are familiar<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_rec01.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="01-preliminaries--p3" href="pdf/mit8_323_s23_rec01.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></span> with–for instance, 10 minutes as the crow fies, or distances between stars in light-years. Here we are doing nothing more than that; all we need is a reference velocity, which special relativity naturally provides (for reasons stated above). By the same argument, using the reference ‘action’ quantity and the uncertainty relation, we see that we can measure momentum as inverse length, or energy as inverse time.

We started with 3 independent dimensionful quantities, and related 2 pairs. Consequentially, in QFT we can express any quantity in terms of length (e.g. fm $`= 1 0^{- 1 5} m`$), or as more often done, a mass scale (e.g. GeV). Working through units one can check that with $`c = \hbar = 1`$,

<a id="eq-1"></a>

```math
[ M ] = [ E ] = [ P ] = [ L ]^{- 1} = [ T ]^{- 1} \qquad \text{(1)}
```

That is, momenta and accessible masses scale with energy, while distance or time scale inversely with energy. This is our result from before, which natural units and dimensional analysis have given us for free.

<a id="01-preliminaries--note-1"></a>Note 1: For instance, we can talk about the length scale associated with a particle of mass $`m`$ just by taking its inverse (in natural units). This is called the Compton wavelength, $`\lambda_{c} = 1 /m`$. Physically, it’s the wavelength of a photon with frequency equal to the rest energy of said particle.

<a id="01-preliminaries--note-2"></a>Note 2: Restoring units. Given a generic measurement in terms of some energy scale, how do we return to normal units? This is done by multiplying our answer by some factors of $`c`$ and $`\hbar`$ to give the desired dimensions. For instance, say we have a volume $`V = 1 0^{- 3}`$ GeV $`{}^{- 3} = 1 0^{- 3} \hbar^{m} c^{n}`$ GeV<sup>−3</sup>. Since volume has dimensions $`[ L ]^{3}`$, a straightforwards calculation gives $`m = n = 3`$. Using 1GeV $`\sim 1 0^{- 1 0} J`$ and substituting SI values of $`c`$ and $`\hbar`$, we get a volume of $`1 0^{- 6}`$ fm<sup>3</sup>.

<a id="02-the-lorentz-group"></a>

## 2 The Lorentz Group

In this section we review special relativity, at the core of which is the study of Lorentz transformations, which form the Lorentz group. You should think of a group as a bag of verbs, a set whose elements act on a system, such as translations or rotations. For instance, ‘turn 30 degrees’, or ‘move 2 units to the right.’ Each element must have an inverse, and you can compose elements by doing one after another.

The Lorentz group can be intimidating, even though as we’ll see there’s nothing to be intimidated about. To drive this point home we’ll start by discussing rotations, which you should all be experts in. Lorentz transformations are just spicy rotations, and all said spice is contained in a single minus sign. If you ever get confused about Lorentz transformations, ask the same question about rotations.

### <a id="s-2-1-rotations"></a>2.1 Rotations

SO(2): Let’s start with the simplest case. Consider the space of proper (orientation preserving) rotational symmetries in 2 dimensions. A point in the plane transforms as:

```math
x \to x \cos \theta + y \sin \theta
```

```math
y \to - x \sin \theta + y \cos \theta
```

I can package this as a column or a row vector:

```math
\begin{pmatrix} x \\ y \end{pmatrix} \to \begin{pmatrix} \cos \theta & \sin \theta \\ - \sin \theta & \cos \theta \end{pmatrix} \begin{pmatrix} x \\ y \end{pmatrix} \quad \left( x \quad y \right) \to \left( x \quad y \right) \begin{pmatrix} \cos \theta & - \sin \theta \\ \sin \theta & \cos \theta \end{pmatrix}
```

<a id="index-notation"></a>Index notation: we can write the rotation as a matrix acting on column vectors as $`x^{i} \to R^{i}{}_{j} x^{j}`$, and row vectors as $`x_{i} \to x_{j} ( R^{T} )^{j}{}_{i}`$.

<div align="right"><a href="pdf/mit8_323_s23_rec01.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_rec01.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

- <a id="02-the-lorentz-group--note-1"></a>Note 1: Einstein summation convention. If an index is repeated, it is assumed to be summed over. This is called a contraction.

- <a id="02-the-lorentz-group--note-2"></a>Note 2: Upper and lower indices. Column (contravariant) vectors always carry upper indices, while row (covariant) vectors always carry lower indices. Contractions are only permitted between an upper index and a lower index, refecting matrix multiplication.<br>
  This is a bookkeeping device that doesn’t matter for rotations, and many authors are fippant about it. However, it is refective of a deep mathematical fact. In general, matrices can act on vectors as a row or a column, and these actions are diferent. For example, this is why quarks are diferent from antiquarks. But when the matrix is real, as for rotations, these actions are the same.

We can check explicitly that in 2D, $`R^{T} R = 𝟙`$, or in index notation $`( R^{T} )^{i}{}_{j} R^{j}{}_{k} = \delta^{i}{}_{k}`$.

SO$`( N )`$: More generally, rotations act linearly on vectors such that distances between vectors are preserved. In Euclidean space, the distance between $`x^{i}`$ and $`y^{i}`$ is given by $`\delta_{ij} x^{i} y^{j}`$. Let us see what this means:

```math
x_{i}y^{i} = \delta_{ij}x^{i}y^{j} \to \delta_{kl}R^{k}{}_{i}R^{l}{}_{j}x^{i}y^{j} = (R^{T})_{il}R^{l}{}_{j}x^{i}y^{j} = x_{i}(R^{T})^{i}{}_{l}R^{l}{}_{j}y^{j}
```

Since this holds for all $`x`$ and $`y`$, this means that we have $`N \times N`$ matrices satisfying $`R^{T} R = 𝟙`$, which is an equivalent way of characterizing rotations.

<a id="the-metric"></a>The metric: this is an inner product on a space, and provides a notion of distance. It is given by a symmetric matrix $`g_{ij}`$, with inner product defned using matrix multiplication, $`\langle \mathbf{x} | \mathbf{y} \rangle = h_{ij} xy^{ij}`$. In Euclidean space, $`h_{ij} = \delta_{ij}`$. A rotation is a transformation preserving the metric: from the above we have

```math
( R^{T} )_{i}{}^{k} \delta_{kl} R^{l}{}_{j} = \delta_{ij} \quad \text{ or } \quad R^{T} 𝟙 R = 𝟙
```

<a id="discrete-transformations"></a>Discrete transformations: another linear transformation that preserves distance is the fip $`( x^{1} ,\dots ,x^{n} ) \to ( - x^{1} ,x^{2} ,\dots ,x^{n} )`$. It is not orientation preserving, and one cannot reach it by performing strictly orientation preserving transformations. Adding the fip to our existing transformations gives O$`( N )`$ instead of SO$`( N )`$. O(2) has 2 connected components, and the component connected to the identity (trivial rotation) is SO$`( n )`$.

Now, we could now more generally ask what a rotation really is, or study in greater detail the algebraic properties of the group of rotations. For us, this is the wrong question to ask. Rather, we ask the question of what we can rotate, i.e. on what kind of objects rotations can (linearly) act. Such a action is called a representation of SO$`( N )`$. This may seem like a less fundamental question, but in physics any group that one encounters always acts on a system. A group is a bag of verbs. By introducing some unrelated math jargon, this approach can be summarized by the following maxim,

<div align="center">

Groups, like men, will be judged by their actions, not their words.

This is why we should study their representations, not their presentations.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Scalars: objects that are invariant under a rotation. For instance, the number 3, the mass of a particle, or the action. They form a 0-dimensional space on which rotations act trivially.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>Vectors: objects that transform as $`v^{i} \to R^{i}{}_{j} v^{j}`$, or $`v_{i} \to v_{j} ( R^{T} )^{j}{}_{i}`$. These objects have 1 index, and examples include a position $`x^{i}`$, a derivative $`\partial_{i}`$, or a 3-momentum $`p^{i}`$ of a particle.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>Tensors: multi-index objects, where each index transforms as a row or column vector. For instance,

```math
T^{i_{1} ,\dots ,i_{m}}{}_{j_{1} ,\dots ,j_{n}} \to R^{i_{1}}{}_{k_{1}} \dots R^{i_{m}}{}_{k_{m}} R_{j_{1}}{}^{l_{1}} \dots R_{j_{m}}{}^{l_{n}} T^{k_{1} , \cdots ,k_{k}}{}_{l_{1} , \cdots \dots ,l_{n}}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">4. </span>Pauli spinors: these are more exotic objects for which we can defne rotations. For SO(3), the rotation matrices are $`2 \times 2`$ acting on a 2D complex space, and look like $`R_{ab} = e^{i\theta_{i} \sigma^{i}{}_{ab}}`$. Here the $`\theta`$’s are constants, and $`\sigma^{i}`$’s are the Pauli matrices.

<div align="right"><a href="pdf/mit8_323_s23_rec01.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_rec01.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

</div>

This is it. A powerful result from representation theory is that any (fnite dimensional) mathematical object that is ‘rotatable’, can be decompose into subobjects that behave as scalars, vectors, tensors, and spinors under rotations.

<a id="02-the-lorentz-group--note"></a>Note: we call objects that don’t change under scalars ‘invariant’, while objects that transform as representations of SO(3) ‘covariant’. We can contract indices of covariant objects (vectors, tensors, etc.) with each other to get something that is invariant, for instance $`x_{i} p^{i}`$ or $`x^{i} \partial_{i}`$.

Finally, we bring up felds. A feld is a function that associates an object to each point in space. These too can be rotated, and we can mainly quote our previous results. The point of caution here is that there are two things that can be rotated–the feld itself as a function over space, and the point in space at which it is evaluated. We want to see how the feld behaves under the former.

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Scalar felds: under a rotation, $`\phi \to \phi^{\prime}`$. Scalar means that if we evaluate the transformed feld at the transformed point $`x^{\prime} = Rx`$, the feld remains the same, $`\phi^{\prime} ( x^{\prime} ) = \phi ( x )`$. We can thus isolate the transformation property of the feld:

```math
\phi ( x ) \to \phi^{\prime} ( x ) = \phi ( R^{- 1} x )
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>Vector felds: $`V^{\mu} \to V^{\prime \mu}`$. The transformation law is

```math
V^{i} ( x ) \to V^{\prime i} ( x ) = R^{i}{}_{j} V^{j} ( R^{- 1} x )
```

The key feature is that it picks up a rotation matrix out front. Again, we need to undo the transformation of the point in space where the feld is evaluated.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>Tensor felds, spinor felds are obtained similarly.

</div>

### <a id="s-2-2-lorentz-transformations"></a>2.2 Lorentz Transformations

We just spent an large amount of time discussing rotations. But this was not in vain; everything we saw can be extended with barely any efort. Lorentz transformations are just rotations, with some extra minus factors we need to keep track of. We denote the (connected part of the) Lorentz group in $`d`$ spacetime dimensions as SO$`( 1 ,d - 1 ) ,`$ with coordinates $`x^{\mu} = ( t, \mathbf{x} ) = ( t, x^{i} )`$.

<a id="the-metric-2"></a>The metric: we know from special relativity that the invariant distance between 2 points in spacetime is given by $`s^{2} = - t^{2} + \mathbf{x}`$<sup>2</sup>. $`s`$ is the norm of $`x^{\mu}`$ with respect to the Minkowski metric,

```math
g_{\mu \nu} = \text{ diag } ( - 1 , + 1 , + 1 , + 1 )
```

The $`- 1`$ contains all the diference between ordinary rotations and the Lorentz group. The inner product between vectors is $`x \cdot y = g_{\mu \nu} xy^{\mu \nu}`$, and the norm of a vector is $`x \cdot x = g_{\mu \nu} xx^{\mu \nu}`$.

<a id="lorentz-transformations"></a>Lorentz transformations: these are the set of symmetries of spacetime preserving the metric, or invariant distance. They act on spacetime vectors as matrices $`\Lambda_{\nu}^{\mu}`$, which as with ordinary rotations, must satisfy

<a id="eq-2"></a>

```math
\Lambda^{\mu}{}_{\rho} g_{\mu \nu} \Lambda^{\nu}{}_{\sigma} = g_{\rho \sigma} \qquad \text{(2)}
```

As with the group of ordinary rotations SO(4) in 4 dimensions, SO$`( 1 , 3 )`$ has 6 independent components, where we can ‘rotate’ any axis into any diferent axis: $`( t, x ) , ( t, y ) , ( t, z ) , ( x, y ) , ( x, z ) , ( y, z )`$. The latter 3 generate the rotations of 3D space. However, because of the $`- 1`$ in the $`tt`$-component of the metric, transformations mixing a time and space axis are phenomenologically diferent. We call these boosts.

- <a id="example"></a>Example: consider a boost between only $`x`$ and $`t`$. These are transformations of $`x`$ and $`t`$ keeping the distance $`t^{2} - x^{2} =`$ cst. This generates motion along hyperbolas (as opposed to circles for rotations). Just like 2D rotations, we may write the most general such transformation explicitly as

  <a id="eq-3"></a>

  ```math
  \begin{pmatrix} x \\ t \end{pmatrix} = \frac{1}{\sqrt{1 - v^{2}}} \begin{pmatrix} 1 & v \\ v & 1 \end{pmatrix} \begin{pmatrix} x \\ t \end{pmatrix} = \begin{pmatrix} \cosh \beta & \sinh \beta \\ \cosh \beta & \sinh \beta \end{pmatrix} \begin{pmatrix} x \\ t \end{pmatrix} \qquad \text{(3)}
  ```

  <div align="right"><a href="pdf/mit8_323_s23_rec01.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
  <hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
  <a id="p6" href="pdf/mit8_323_s23_rec01.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

  Here $`v`$ is just a parameter. We recognize $`\tfrac{1}{\sqrt{1 - v^{2}}} = \gamma = \cosh \beta`$, where $`\beta`$ is the rapidity.

<a id="aside"></a>Aside: parameterizing the Lorentz group. Lie groups, Lie algebras, and the exponential map.

- It is not difcult to write rotations or boosts between any 2 axes. When you compose them, however, it is much easier to use a matrix exponential to write a generic $`\Lambda`$. I could have also done this for ordinary rotations–this provides a profound mathematical alternative to the mess that is the Euler angles. For the Lorentz group one has:

  <a id="eq-4"></a>

  ```math
  \Lambda = \exp ( i\beta_{i} K_{i} + i\theta_{i} J_{i} ) = \exp \left( \frac{i}{2} \omega_{\mu \nu} \mathcal{J}^{\mu \nu} \right) = \lim_{n \to \infty} \left( 𝟙 + \frac{1}{n} \frac{i}{2} \omega_{\mu \nu} \mathcal{J}^{\mu \nu} \right)^{n} \qquad \text{(4)}
  ```

  Here $`K_{i} , J_{i}`$ are antisymmetric $`4 \times 4`$ matrices generating boosts and rotations respectively, with non-vanishing components:

  ```math
  ( J_{i} )_{jk} = - i\epsilon_{ijk} \quad ( K_{i} )_{0 j} = \delta_{ij} = - ( K_{i} )_{j 0}
  ```

  They can be packaged nicely as a tensor of $`4 \times 4`$ matrices $`\mathcal{J}^{\mu \nu}`$. Furthermore, $`\omega_{\mu \nu}`$ can be related to the rapidities and rotation angles from before:

  ```math
  \mathcal{J}^{\mu \nu} = \begin{pmatrix} 0 & K_{1} & K_{2} & K_{3} \\ - K_{1} & 0 & J_{3} & - J_{2} \\ - K_{2} & - J_{3} & 0 & J_{1} \\ - K_{3} & J_{2} & - J_{1} & 0 \end{pmatrix} \quad \omega_{\mu \nu} = \begin{pmatrix} 0 & \beta_{1} & \beta_{2} & \beta_{3} \\ - \beta_{1} & 0 & \theta_{3} & - \theta_{2} \\ - \beta_{2} & - \theta_{3} & 0 & \theta_{1} \\ - \beta_{3} & \theta_{2} & - \theta_{1} & 0 \end{pmatrix}
  ```

- In the last equality of (4), we have used the exponential map to write a general Lorentz transformation as the composition of infnitesimal Lorentz transformations, meaning they are infnitesimally close to the identity. Intuitively this makes sense, I can add infnitesimal transformations to get something fnite. The consequences of this are hefty–in particular, I can know almost everything about the Lorentz group (as in, aside from some topological data) just by studying the group in an infnitesimal neighborhood of the identity.<br>
  A more familiar example might be the space of 2D rotations SO(2), which is just a circle parameterized by the rotation angle. Very close to the identity $`( \theta = 0 )`$, this just looks like a line.

- More generally, the rotation and Lorentz groups are special cases of Lie groups, which are groups with continuous parameters. The Lie algebra is the tangent space of the Lie group at the identity, and you can always defne an exponential which maps the Lie algebra to the Lie group. These form a core area of study in high energy theory.

<a id="discrete-transformations-2"></a>Discrete transformations: so far, we have only looked at SO$`( 1 , 3 )`$ which is the part of the Lorentz group connected to the identity. This called the proper orthochronous subgroup. Just like with the rotation group, the Lorentz group is disconnected, but it has 4 disconnected components instead of 2. From SO$`( 1 , 3 )`$ one can access the other 3 by acting with parity $`P : ( t, x, y, z ) \to ( t, - x, - y, - z )`$ or time-reversal $`T : ( t, x, y, z ) \to ( - t, x, y, z )`$. Together, $`P`$ and $`T`$ generate the set $`\{ 1 , P, T, P T \}`$, which is isomorphic to $`\mathbb{Z}_{2} \times \mathbb{Z}_{2}`$.

As before, we can consider objects which can be Lorentz transformed–that is, both rotated and boosted. For scalars, vectors, and tensors, the analysis proceeds identically, just replacing Roman indices with Greek ones, and $`R^{i}{}_{j}`$ with $`\Lambda^{\mu}{}_{\nu}`$. Examples of scalars include a particle’s mass or the action. Vectors include $`x^{\mu} = ( t, x^{i} ) , p^{\mu} = ( E,p^{i} )`$, and $`\partial^{\mu} = ( \partial^{t} ,\partial^{i} )`$. The discussion for scalar, vector, and tensor felds also proceeds identically. If you’re not familiar with it, it’s a good exercise to go over everything we did for rotations, and write it for Lorentz transformations. As a fnal note, the spinors and spinor felds we get are more tricky; the resulting objects that can be rotated and boosted are called Weyl spinors, which difer a bit from Pauli spinors. You’ll see much more on spinors in the weeks to come.

<div align="right"><a href="pdf/mit8_323_s23_rec01.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p7" href="pdf/mit8_323_s23_rec01.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[PDF p. 7]</sup></a> <sup>Why Fields?</sup>

<div align="right"><a href="pdf/mit8_323_s23_rec01.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="02-the-lorentz-group--p3" href="pdf/mit8_323_s23_rec01.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

I’d like to end of today by answering one of the big questions which is often obscured. This is to address the F in ‘QFT’. Where do the felds come from? They are not found in the axioms of either QM or SR. The claim is the following: any theory combining both QM and SR describing even just 1 particle necessitates a description using felds. Here we outline the argument.

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Special Relativity and Symmetries<br>
From SR we have the symmetries of our theory: rotations, boosts, and translations. Physics should be the same regardless of whether I do it here or turn 30 degrees walk 2 meters, and jump aboard a train going half the speed of light. The group that combines all of these is called the Poincaré group, which I get by adding translations to the Lorentz group.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>Describing Particles<br>
We know that our universe has particles, with momentum, mass, spin, and all sorts of quantum numbers. If we rotate or boost to change frame, only the momenta and spin component (say, $`S_{z}`$) change, and both change in a Poincaré-invariant way. The other quantum numbers are invariant. This motivates the defnition of a particle a set of states that mix only among themselves under Poincare transformations.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>Quantum Mechanics and Representations<br>
In QM, the states representing a particle form a vector space, and we have argued that the Poincaré group must act naturally on it, $`| \psi \rangle \to \mathcal{P} | \psi \rangle`$. A set of objects $`| \psi \rangle`$ which mix under the action of a group is a representation. We saw some representations of this group earlier: scalars, vectors, tensors, and spinors. These are fnite-dimensional representations, with dimensions 1, 4, 16, etc. We saw how they transform under rotations and boosts, and they are invariant under rotations. So far this is fne. We can describe particles without felds. The moral here is that ‘particles transform under irreducible representations of the Poincare group.’ Weinberg uses this as the defnition of what a particle is.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">4. </span>Unitarity<br>
But when we add one more condition required from quantum mechanics, we will see that we need felds. This is the notion of unitarity. In particular, we need matrix elements to be invariant under Poincaré transformations:

```math
\mathcal{M} = \langle \psi_{1} | \psi_{2} \rangle = \langle \mathcal{P} \psi_{1} | \mathcal{P} \psi_{2} \rangle = \langle \psi_{1} | \mathcal{P}^{\dagger} \mathcal{P} | \psi_{2} \rangle
```

This requires $`\mathcal{P}^{\dagger} \mathcal{P} = 𝟙`$, i.e. the matrices which encode the action of Poincaré transformations must be unitary. The problem lies in that there exist no fnite-dimensional unitary representations of the Poincaré group. Therefore, if we assume unitarity, particles cannot be described the same way as traditional quantum mechanics.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">5. </span>Wigner’s classifcation<br>
Eugene Wigner classifed all the unitary Poincaré representations all the way back in 1939. All of these are infnite dimensional, and have natural descriptions in terms of felds. Neither I nor Hong will go through this proof, you can fnd it in Weinberg Chapter 2 if you’re interested. The key lies in that the group acts on the feld’s spacetime dependence in a way which restores unitarity. But we have reached the moral I’d like all of you to take away, which is that any theory combining both QM and SR describing particles necessitates a description using felds.

```math
7
```

</div>


---

[← Lecture 26 Notes](29a-lecture-26-notes.md) · [Contents](00-contents.md) · [Recitation 2 →](31-recitation-2.md)
